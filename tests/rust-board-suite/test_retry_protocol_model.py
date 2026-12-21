"""Executable model of the retry protocol that the Rust board's references recommend.

What this establishes, and what it does not:
- It is a deterministic Python model of one protocol: a caller-supplied idempotency key bound
  to a payload fingerprint, a durable local intent record, a provider that deduplicates keys
  for a bounded retention window, and reconciliation before any resubmission. It explores
  every crash point, a retry inside and outside the retention window, a changed payload, and
  every interleaving of two concurrent submissions.
- It proves properties of this model only. It says nothing about any Rust service, database,
  driver or payment provider. A real provider's key scope and retention must come from that
  provider's contract.
- Modelling assumptions, not proven: the provider is atomic and linearizable, its lookup is
  consistent with acceptance, it has no "processing" status, and service and provider share
  one clock. A retry at exactly the retention boundary is still inside the window. The
  provider runs in two modes, both explored: one replays the stored receipt for a same-key
  resubmission, one answers it as a duplicate without a receipt; only the second makes a
  missing lookup observable. The in-flight lease the reference recommends is not modelled; concurrent
  same-key submissions are protected here only by the provider's deduplication. An
  eventually consistent lookup, clock skew or a lease bug cannot show up in this model.
- Each mutant removes one protection the references name. The suite passes only if the
  intended invariant kills each mutant, so a check that passes for the wrong reason fails.

Decision this supports (skills/rust/rust-domain-api-correctness/references/
operation-identity-and-ambiguous-outcomes.md, and the corrected design in
skills/rust/rust-async-concurrency/references/cancellation-and-durable-effects.md): a lost
reply never establishes failure, a key never returns another payload's result, and once the
provider can no longer answer for a key the outcome stays pending instead of being retried.

Synthetic data only. No network, clock or randomness.
"""
from __future__ import annotations

import itertools
import unittest
from dataclasses import dataclass, field, replace

RETENTION = 10
CRASH_POINTS = (None, "intent", "lookup", "provider", "commit")


@dataclass(frozen=True)
class Config:
    bind_payload: bool = True          # key bound to a payload fingerprint
    provider_honours_keys: bool = True  # external uniqueness, not only local
    blind_retry_after_expiry: bool = False
    retry_mints_new_key: bool = False   # client treats a timeout as failure
    dedup_by_fingerprint: bool = False  # identity taken from payload, not intent
    reconcile_known_outcome: bool = True
    resubmit_unsent: bool = True        # not found inside the window: resubmit, same key
    service_window: int = RETENTION     # must never exceed the provider's retention
    skip_lookup: bool = False           # mutant: resubmit without asking the provider first
    provider_replays: bool = True       # environment, not a protection: both modes explored


@dataclass
class Provider:
    honours_keys: bool
    replays: bool = True  # False: a same-key resubmission gets "duplicate", no receipt
    records: dict = field(default_factory=dict)   # key -> (fingerprint, receipt, accepted_at)
    debits: list = field(default_factory=list)    # durable effect log: (key, fingerprint)

    def submit(self, key: str, fp: str, now: int) -> tuple[str, str | None]:
        rec = self.records.get(key)
        if self.honours_keys and rec and now - rec[2] <= RETENTION:
            if rec[0] != fp:
                return ("conflict", None)
            return ("ok", rec[1]) if self.replays else ("duplicate", None)
        receipt = f"{key}|{fp}|{len(self.debits)}"
        self.debits.append((key, fp))
        if self.honours_keys:
            self.records[key] = (fp, receipt, now)
        return ("ok", receipt)

    def lookup(self, key: str, now: int):
        rec = self.records.get(key) if self.honours_keys else None
        return rec if rec and now - rec[2] <= RETENTION else None


@dataclass
class Service:
    cfg: Config
    provider: Provider
    ledger: dict = field(default_factory=dict)  # identity -> durable intent record

    def handle(self, key: str, fp: str, now: int):
        """A generator: each yield is a point where the process can crash or interleave."""
        ident = fp if self.cfg.dedup_by_fingerprint else key
        rec = self.ledger.get(ident)
        if rec is None:  # insert-if-absent is atomic: no yield between get and insert
            rec = self.ledger[ident] = {"fp": fp, "state": "intent", "t": now, "receipt": None}
            yield "intent"
        elif self.cfg.bind_payload and rec["fp"] != fp:
            return ("conflict", None)
        elif rec["state"] == "settled":
            return ("settled", rec["receipt"])
        else:
            if not self.cfg.reconcile_known_outcome:
                return ("pending", None)
            found = None if self.cfg.skip_lookup else self.provider.lookup(ident, now)
            yield "lookup"
            if found:
                rec.update(state="settled", receipt=found[1])
                return ("settled", found[1])
            if now - rec["t"] > self.cfg.service_window and not self.cfg.blind_retry_after_expiry:
                rec["state"] = "pending"
                return ("pending", None)  # provider can no longer answer: hold, reconcile
            if not self.cfg.resubmit_unsent:
                return ("pending", None)
        status, receipt = self.provider.submit(ident, fp, now)
        yield "provider"
        if status == "conflict":
            return ("conflict", None)
        if status == "duplicate":  # accepted earlier, receipt not given: hold, reconcile
            rec["state"] = "pending"
            return ("pending", None)
        rec.update(state="settled", receipt=receipt)
        yield "commit"
        return ("settled", receipt)


def run(gen, crash_at=None):
    """Drive a handler to completion, or stop it after `crash_at` (None when it crashed)."""
    try:
        while True:
            if next(gen) == crash_at:
                return None
    except StopIteration as done:
        return done.value


@dataclass
class World:
    cfg: Config
    svc: Service = None
    # Harness ground truth, never visible to the service: (key, fingerprint) -> intent.
    op_of: dict = field(default_factory=dict)
    responses: list = field(default_factory=list)  # (op, fingerprint, response)

    def __post_init__(self):
        self.svc = Service(self.cfg, Provider(self.cfg.provider_honours_keys,
                                              self.cfg.provider_replays))

    def request(self, op: str, key: str, fp: str):
        self.op_of.setdefault((key, fp), op)
        return key, fp

    def violations(self) -> set[str]:
        """Names of the invariants this run broke."""
        bad = set()
        per_op: dict[str, int] = {}
        for key, fp in self.svc.provider.debits:
            op = self.op_of.get((key, fp), key)
            per_op[op] = per_op.get(op, 0) + 1
        if any(n > 1 for n in per_op.values()):
            bad.add("at-most-one-debit-per-intent")
        for op, fp, resp in self.responses:
            if resp is None or resp[0] != "settled":
                continue
            r_key, r_fp, _ = resp[1].split("|")
            if r_fp != fp:
                bad.add("never-return-another-payloads-result")
            if self.op_of.get((r_key, r_fp), r_key) != op:
                bad.add("settled-only-by-own-debit")
        return bad


def scenario_crash_then_retry(cfg: Config, crash_at, delay: int, changed: bool) -> World:
    w = World(cfg)
    key, fp = w.request("op1", "k1", "A")
    w.responses.append(("op1", fp, run(w.svc.handle(key, fp, 0), crash_at)))
    retry_key = "k1-retry" if cfg.retry_mints_new_key else key
    retry_fp = "B" if changed else fp
    # A changed payload under the same key is a different, conflicting intent.
    op = "op1-changed" if changed else "op1"
    w.request(op, retry_key, retry_fp)
    w.responses.append((op, retry_fp, run(w.svc.handle(retry_key, retry_fp, delay))))
    return w


def scenario_race(cfg: Config, order: tuple[int, ...], fps=("A", "A")) -> World:
    w = World(cfg)
    gens, results = [], [None, None]
    for i, fp in enumerate(fps):
        op = "op1" if fp == fps[0] else "op1-changed"
        w.request(op, "k1", fp)
        gens.append((op, fp, w.svc.handle("k1", fp, 0)))
    done = [False, False]
    for who in order:
        if done[who]:
            continue
        try:
            next(gens[who][2])
        except StopIteration as stop:
            results[who], done[who] = stop.value, True
    for who in (0, 1):  # finish whatever the schedule left running
        if not done[who]:
            results[who] = run(gens[who][2])
    for (op, fp, _g), res in zip(gens, results):
        w.responses.append((op, fp, res))
    return w


def scenario_legitimate_repeat(cfg: Config) -> World:
    """Two authorized purchases of the same amount: distinct intents, distinct keys."""
    w = World(cfg)
    for op, key in (("op1", "k1"), ("op2", "k2")):
        k, fp = w.request(op, key, "A")
        w.responses.append((op, fp, run(w.svc.handle(k, fp, 0))))
    return w


def scenario_known_outcome(cfg: Config) -> World:
    """Control: the reply was lost after the provider accepted; retry inside retention."""
    return scenario_crash_then_retry(cfg, "provider", 1, changed=False)


def all_violations(cfg: Config) -> set[str]:
    """Every invariant broken in either provider mode."""
    bad: set[str] = set()
    for replays in (True, False):
        bad |= _violations_in_one_mode(replace(cfg, provider_replays=replays))
    return bad


def _violations_in_one_mode(cfg: Config) -> set[str]:
    bad: set[str] = set()
    for crash_at, delay, changed in itertools.product(
            CRASH_POINTS, (1, RETENTION, RETENTION + 1, RETENTION + 5), (False, True)):
        bad |= scenario_crash_then_retry(cfg, crash_at, delay, changed).violations()
    for order in set(itertools.permutations((0, 0, 0, 0, 1, 1, 1, 1))):
        for fps in (("A", "A"), ("A", "B")):
            bad |= scenario_race(cfg, order, fps).violations()
    w = scenario_legitimate_repeat(cfg)
    bad |= w.violations()
    if len(w.svc.provider.debits) != 2:
        bad.add("legitimate-repeat-gets-its-own-effect")
    w = scenario_known_outcome(cfg)
    if w.responses[-1][2] is None or w.responses[-1][2][0] != "settled":
        bad.add("known-outcome-is-recovered")
    w = scenario_crash_then_retry(cfg, "intent", 1, changed=False)  # never reached provider
    if w.responses[-1][2] is None or w.responses[-1][2][0] != "settled" \
            or len(w.svc.provider.debits) != 1:
        bad.add("unsent-intent-is-completed")
    return bad


class RetryProtocolModel(unittest.TestCase):
    def test_recommended_protocol_holds_every_invariant(self):
        self.assertEqual(all_violations(Config()), set())

    def test_known_outcome_is_recovered_without_a_second_debit(self):
        w = scenario_known_outcome(Config())
        self.assertEqual(w.responses[-1][2][0], "settled")
        self.assertEqual(len(w.svc.provider.debits), 1)

    def test_unknown_outcome_after_retention_stays_pending(self):
        w = scenario_crash_then_retry(Config(), "provider", RETENTION + 5, changed=False)
        self.assertEqual(w.responses[-1][2], ("pending", None))
        # The effect did happen: pending is the truthful answer, not "failed".
        self.assertEqual(len(w.svc.provider.debits), 1)

    def test_changed_payload_under_same_key_is_rejected_without_effect(self):
        for crash_at in CRASH_POINTS:
            w = scenario_crash_then_retry(Config(), crash_at, 1, changed=True)
            with self.subTest(crash_at=crash_at):
                self.assertEqual(w.responses[-1][2], ("conflict", None))
                self.assertNotIn(("k1", "B"), w.svc.provider.debits)

    def test_each_mutant_is_killed_by_the_intended_invariant(self):
        mutants = {
            "no payload binding": (Config(bind_payload=False),
                                   "never-return-another-payloads-result"),
            "local uniqueness only": (Config(provider_honours_keys=False),
                                      "at-most-one-debit-per-intent"),
            "blind retry after expiry": (Config(blind_retry_after_expiry=True),
                                         "at-most-one-debit-per-intent"),
            "retry mints a new key": (Config(retry_mints_new_key=True),
                                      "at-most-one-debit-per-intent"),
            "identity from payload": (Config(dedup_by_fingerprint=True),
                                      "legitimate-repeat-gets-its-own-effect"),
            "never reconcile": (Config(reconcile_known_outcome=False),
                                "known-outcome-is-recovered"),
            "service window longer than provider's": (Config(service_window=RETENTION + 4),
                                                      "at-most-one-debit-per-intent"),
            "never resubmit an unsent intent": (Config(resubmit_unsent=False),
                                                "unsent-intent-is-completed"),
            "resubmit without lookup": (Config(skip_lookup=True),
                                        "known-outcome-is-recovered"),
        }
        for name, (cfg, invariant) in mutants.items():
            with self.subTest(mutant=name):
                self.assertIn(invariant, all_violations(cfg), f"{name} survived")


if __name__ == "__main__":
    unittest.main()
