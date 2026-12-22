//! The fixed performance corpus (requirements.md, "Performance Acceptance
//! Protocol"): 5,000 agents, 4,000 skills, 200 roles, 400 MCP references and
//! 400 rules, written as one catalog checkout. The bytes depend only on this
//! file: no clock, no environment, a fixed-seed PRNG and hand-ordered JSON
//! keys, so `hashes.json` can pin them. Any change here needs new hashes.

use std::{fs, io, path::Path};

pub const AGENTS: usize = 5_000;
pub const SKILLS: usize = 4_000;
pub const ROLES: usize = 200;
pub const MCP_REFERENCES: usize = 400;
pub const RULES: usize = 400;
/// Every summary's length in characters (Unicode scalar values).
pub const SUMMARY_CHARS: usize = 256;
/// One entity in this many has non-ASCII text in its name and its summary.
const NON_ASCII_EVERY: usize = 6;

/// Values the agent and skill schemas both accept.
const PROVIDERS: [&str; 20] = [
    "aws",
    "azure",
    "databricks",
    "finance",
    "frontend",
    "gcp",
    "generic",
    "istio",
    "java",
    "kubernetes",
    "kyverno",
    "legal",
    "oci",
    "oracle",
    "python",
    "rust",
    "salesforce",
    "sap",
    "snowflake",
    "terraform",
];
/// The narrower provider list of the MCP reference and rule schemas.
const REFERENCE_PROVIDERS: [&str; 12] = [
    "aws",
    "azure",
    "databricks",
    "gcp",
    "generic",
    "kubernetes",
    "microsoft",
    "multi-cloud",
    "oci",
    "oracle",
    "snowflake",
    "terraform",
];
const HARNESSES: [&str; 7] = [
    "claude-code",
    "codex",
    "copilot",
    "cursor",
    "gemini",
    "kiro",
    "other",
];
// No word, ID or provider holds a "q", and only IDs hold digits: the matcher
// is a subsequence matcher, so a query with a "q" is a certain no-match and
// an exact ID stays selective against 256-character summaries.
const WORDS: [&str; 40] = [
    "access",
    "advice",
    "audit",
    "backup",
    "baseline",
    "boundary",
    "budget",
    "cluster",
    "control",
    "coverage",
    "data",
    "delivery",
    "drift",
    "evidence",
    "failover",
    "gateway",
    "identity",
    "incident",
    "ingress",
    "isolation",
    "latency",
    "ledger",
    "migration",
    "network",
    "observer",
    "pipeline",
    "policy",
    "posture",
    "privilege",
    "recovery",
    "registry",
    "release",
    "review",
    "rollback",
    "routing",
    "runtime",
    "secret",
    "storage",
    "telemetry",
    "workload",
];
const NON_ASCII: [&str; 12] = [
    "café",
    "Zürich",
    "東京",
    "señal",
    "größe",
    "données",
    "проверка",
    "Ελλάδα",
    "検証",
    "보안",
    "Ωmega",
    "naïve",
];

/// SplitMix64 with a fixed seed: small, portable and never seeded from the
/// environment.
struct Random(u64);

impl Random {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    fn pick<'a>(&mut self, values: &[&'a str]) -> &'a str {
        values[(self.next() % values.len() as u64) as usize]
    }
}

/// A JSON string literal.
fn text(value: &str) -> String {
    serde_json::Value::from(value).to_string()
}

fn list(values: &[String]) -> String {
    let values: Vec<String> = values.iter().map(|value| text(value)).collect();
    format!("[{}]", values.join(","))
}

/// An object in the given key order; an absent optional field is `None`.
fn object(fields: &[(&str, Option<String>)]) -> String {
    let fields: Vec<String> = fields
        .iter()
        .filter_map(|(key, value)| Some(format!("{}:{}", text(key), value.as_ref()?)))
        .collect();
    format!("{{{}}}", fields.join(","))
}

fn capitalized(word: &str) -> String {
    let mut letters = word.chars();
    letters.next().map_or_else(String::new, |first| {
        first.to_uppercase().chain(letters).collect()
    })
}

fn display_name(random: &mut Random, accented: bool) -> String {
    let first = capitalized(random.pick(&WORDS));
    let second = capitalized(random.pick(&WORDS));
    if accented {
        format!("{first} {} {second}", random.pick(&NON_ASCII))
    } else {
        format!("{first} {second}")
    }
}

/// Exactly `SUMMARY_CHARS` characters, ending in a full stop.
fn summary(random: &mut Random, accented: bool) -> String {
    let mut words = vec![capitalized(random.pick(&WORDS))];
    let mut length = words[0].chars().count();
    while length < SUMMARY_CHARS {
        // The second word, so truncation never removes the last non-ASCII one.
        let word = if accented && words.len() % 8 == 1 {
            random.pick(&NON_ASCII)
        } else {
            random.pick(&WORDS)
        };
        length += 1 + word.chars().count();
        words.push(word.to_string());
    }
    let mut summary: String = words.join(" ").chars().take(SUMMARY_CHARS - 1).collect();
    summary.push('.');
    summary
}

fn harnesses(index: usize) -> Vec<String> {
    (0..=index % 3)
        .map(|step| HARNESSES[(index / 3 + step * 2) % HARNESSES.len()].to_string())
        .collect()
}

pub fn agent_id(index: usize) -> String {
    format!(
        "perf-{}-{}-agent-{index:05}",
        PROVIDERS[index % PROVIDERS.len()],
        WORDS[index / PROVIDERS.len() % WORDS.len()]
    )
}

fn skill_id(index: usize) -> String {
    format!(
        "perf-{}-{}-skill-{index:05}",
        PROVIDERS[index % PROVIDERS.len()],
        WORDS[(index / PROVIDERS.len() + 7) % WORDS.len()]
    )
}

/// The fields every catalog entity shares, in catalog order. The version is
/// separate: agents and skills require one, the strict loader refuses it on
/// MCP references and rules.
fn common(
    random: &mut Random,
    (kind, directory, id): (&str, &str, &str),
    provider: &str,
    index: usize,
) -> Vec<(&'static str, Option<String>)> {
    let accented = index.is_multiple_of(NON_ASCII_EVERY);
    let source = ["original", "adapted", "reference-only"][index % 3];
    vec![
        ("id", Some(text(id))),
        ("name", Some(text(&display_name(random, accented)))),
        ("type", Some(text(kind))),
        ("provider", Some(text(provider))),
        ("harnesses", Some(list(&harnesses(index)))),
        ("summary", Some(text(&summary(random, accented)))),
        ("source_type", Some(text(source))),
        (
            "official_docs",
            Some(list(&[format!("https://example.invalid/{directory}/{id}")])),
        ),
        (
            "security_notes",
            Some(text("Synthetic performance fixture entry; never executed.")),
        ),
        ("last_verified", Some(text("2026-01-01"))),
        ("path", Some(text(&format!("{directory}/{id}/")))),
    ]
}

/// `value` for one entity in `every`, otherwise an absent field.
fn sometimes(index: usize, every: usize, value: String) -> Option<String> {
    index.is_multiple_of(every).then_some(value)
}

fn agent(random: &mut Random, index: usize) -> String {
    let id = agent_id(index);
    let provider = PROVIDERS[index % PROVIDERS.len()];
    let mut fields = common(random, ("agent", "agents", &id), provider, index);
    let tier = ["static-review", "read-only-runtime", "mutating-runtime"][index % 3];
    let lifecycle = ["experimental", "beta", "stable", "deprecated"][index % 4];
    // Absent, declared empty and declared with one companion.
    let companions = match index % 3 {
        0 => None,
        1 => Some(list(&[])),
        _ => Some(list(&[skill_id(index % SKILLS)])),
    };
    let variant = object(&[("codex", Some(text(&format!("agents/{id}/codex.toml"))))]);
    let coverage = object(&[("regions", Some(list(&["fixture-region".to_string()])))]);
    fields.extend([
        ("version", Some(text("1.0.0"))),
        ("companion_skills", companions),
        ("execution_tier", sometimes(index, 2, text(tier))),
        ("lifecycle", sometimes(index, 5, text(lifecycle))),
        ("harness_variants", sometimes(index, 4, variant)),
        ("author", sometimes(index, 3, text("fixture"))),
        ("provider_coverage", sometimes(index, 10, coverage)),
    ]);
    object(&fields)
}

fn skill(random: &mut Random, index: usize) -> String {
    let id = skill_id(index);
    let provider = PROVIDERS[index % PROVIDERS.len()];
    let mut fields = common(random, ("skill", "skills", &id), provider, index);
    fields.extend([
        ("version", Some(text("1.0.0"))),
        ("author", sometimes(index, 2, text("fixture"))),
        ("category", sometimes(index, 3, text("review"))),
        (
            "companion_agents",
            sometimes(index, 4, list(&[agent_id(index % AGENTS)])),
        ),
        ("lifecycle", sometimes(index, 5, text("stable"))),
        ("production_allowed", sometimes(index, 6, "false".into())),
    ]);
    object(&fields)
}

fn mcp_reference(random: &mut Random, index: usize) -> String {
    let provider = REFERENCE_PROVIDERS[index % REFERENCE_PROVIDERS.len()];
    let id = format!("perf-{provider}-mcp-{index:05}");
    let mut fields = common(random, ("mcp-reference", "mcp", &id), provider, index);
    let trust = object(&[
        ("mutation_capable", Some("false".into())),
        ("requires_egress", Some("true".into())),
        ("requires_credentials", Some("false".into())),
        ("signed_release", Some(text("unknown"))),
        ("pin_strategy", Some(text("version"))),
    ]);
    fields.extend([
        (
            "official_project_url",
            Some(text(&format!("https://example.invalid/project/{id}"))),
        ),
        ("vendor", Some(text("fixture"))),
        ("auth_model", Some(text("none: synthetic reference"))),
        ("install_example", Some(text("not installable: fixture"))),
        ("unofficial_warning", Some(text("Synthetic fixture entry."))),
        ("trust_matrix", sometimes(index, 2, trust)),
    ]);
    object(&fields)
}

fn rule(random: &mut Random, index: usize) -> String {
    let provider = REFERENCE_PROVIDERS[index % REFERENCE_PROVIDERS.len()];
    let id = format!("perf-{provider}-rule-{index:05}");
    let mut fields = common(random, ("rule", "rules", &id), provider, index);
    fields.push(("author", sometimes(index, 2, text("fixture"))));
    object(&fields)
}

fn role(random: &mut Random, index: usize) -> (String, String) {
    let accented = index.is_multiple_of(NON_ASCII_EVERY);
    let agents: Vec<String> = (0..3).map(|n| agent_id(index * 20 + n)).collect();
    let body = object(&[
        ("label", Some(text(&display_name(random, accented)))),
        ("description", Some(text(&summary(random, accented)))),
        ("agents", Some(list(&agents))),
        ("skills", sometimes(index, 2, list(&[skill_id(index * 20)]))),
    ]);
    (format!("perf-role-{index:05}"), body)
}

fn array(count: usize, mut entity: impl FnMut(usize) -> String) -> String {
    let entities: Vec<String> = (0..count).map(&mut entity).collect();
    format!("[\n{}\n]\n", entities.join(",\n"))
}

/// Every file of the checkout, as (path relative to its root, bytes).
pub fn files() -> Vec<(&'static str, String)> {
    let mut random = Random(0x7666_612d_7065_7266);
    let agents = array(AGENTS, |index| agent(&mut random, index));
    let skills = array(SKILLS, |index| skill(&mut random, index));
    let roles: Vec<String> = (0..ROLES)
        .map(|index| {
            let (id, body) = role(&mut random, index);
            format!("{}:{body}", text(&id))
        })
        .collect();
    let roles = format!(
        "{{\"version\":\"performance-1\",\"description\":\"Performance fixture roles\",\
         \"roles\":{{\n{}\n}}}}\n",
        roles.join(",\n")
    );
    let mcp = array(MCP_REFERENCES, |index| mcp_reference(&mut random, index));
    let rules = array(RULES, |index| rule(&mut random, index));
    vec![
        (
            "package.json",
            "{\"name\":\"@raishin/vanguard-frontier-agentic\"}\n".into(),
        ),
        ("catalog/agents.json", agents),
        ("catalog/skills.json", skills),
        ("catalog/install-roles.json", roles),
        ("catalog/mcp-references.json", mcp),
        ("catalog/rules.json", rules),
        (
            "catalog/asset-integrity.json",
            "{\"manifest_version\":1,\"algorithm\":\"sha256\",\
             \"scope\":{\"trees\":[],\"root_files\":[]},\"trees\":[],\"root_files\":[],\
             \"aggregate_sha256\":\"fixture-not-a-verification-result\"}\n"
                .into(),
        ),
    ]
}

/// Write the checkout below `root`, which must not hold one yet.
pub fn write(root: &Path) -> io::Result<()> {
    fs::create_dir(root.join("catalog"))?;
    for (path, contents) in files() {
        fs::write(root.join(path), contents)?;
    }
    Ok(())
}
