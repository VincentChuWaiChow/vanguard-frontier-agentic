# Intel macOS local sandbox

This optional Docker-OSX/QEMU sandbox is for local CLI/build experiments, not
production or GPUI acceptance. It requests an **Intel macOS Sequoia guest**.
The Linux wrapper is `linux/amd64`; this does not provide Apple Silicon.
**ARM64, Metal rendering and the GPUI window remain unverified.** A VNC desktop
or successful build does not close the macOS native gate.

The pinned image was pulled and the container launched on November 29, 2026.
Its startup scripts and Sequoia downloader support were inspected. The installer
download completed, QEMU and VNC started, and correct-password acceptance plus
wrong-password rejection were verified. This does not prove a visible guest boot,
installed macOS, guest networking or disk persistence across restarts.

## Prerequisites and observed host

- A local x86-64 Linux Docker daemon with working `/dev/kvm` access. The Ubuntu
  CLI session has no such device, but a read-only check on November 29, 2026 found
  it in the **Docker Desktop daemon's `docker-desktop` WSL distribution**, with
  KVM and KVM-AMD loaded. Device presence is not a successful guest-boot test.
- Docker Compose v2 or later, a native VNC client, and sufficient backing-VM
  resources: this configuration caps the container at four CPUs and 12 GiB RAM,
  with an 8 GB guest. Allow substantial disk space for the image, installer and
  growing guest disk; the inspected image's Makefile creates a sparse `256G`
  virtual disk, which can grow substantially as the guest writes data.
- Review the upstream image's trust and the applicable macOS software terms
  before downloading or using it. No account credentials are supplied or mounted.

For Docker Engine running directly in Linux/WSL, check that host's KVM device:

```bash
uname -m
test -c /dev/kvm && test -r /dev/kvm && test -w /dev/kvm
```

The **Docker daemon's host**, not just the CLI host, needs the device. A Docker
Desktop or remote Docker context may use a different VM; the local check cannot
certify that VM's KVM support. For the Docker Desktop WSL backend, a read-only
daemon-host check from a WSL terminal is:

```bash
wsl.exe --distribution docker-desktop --exec sh -c \
  'test -c /dev/kvm && test -d /sys/module/kvm'
```

The inspected daemon reports Linux/x86-64, twelve CPUs and about 47 GiB RAM,
which exceeds this configuration's CPU/memory limits. The image was pulled on
November 29, 2026. Its registry manifest advertises about 1.16 GiB of
compressed image layers, excluding the macOS installer and growing VM disk.
The same preflight found no existing project container or `vm-data` volume and
no Windows listeners on the requested ports. Recheck before starting; these are
observations, not reservations. The subsequent user-requested launch created
the project container and storage, and reached QEMU with KVM-only configuration.
Guest boot and graphics remain unverified until separately observed.

Preparing/validating these files does not install
KVM or change host groups, kernels, virtualization settings or Docker configuration.
However, upstream startup code uses `sudo` and attempts to change `/dev/kvm`
ownership, as confirmed by inspection of the pinned image's startup scripts.
Review this daemon-host device-permission risk before
starting and do not treat this VM wrapper as a hardened isolation boundary.
Software CPU emulation is deliberately not enabled as a hidden fallback.

## Validate without starting anything

From the repository root in Linux/WSL:

```bash
compose=tools/vfa-desktop/dev/macos/compose.yaml
docker compose -f "$compose" config --quiet
python3 tools/vfa-desktop/dev/macos/test_compose.py
```

The test renders Compose JSON without contacting the daemon or pulling images.
It checks the image pin, Intel platform, local-only ports, KVM-only device access,
VNC password requirement, named storage and absence of privileged/host namespaces.

## Start only after prerequisites are satisfied

Starting is a deliberate local action. These commands can pull the pinned Linux image and
download a macOS installer, create a network/volume and consume substantial time
and disk. Guest outbound network access is enabled; this is not an offline VM.

```bash
compose=tools/vfa-desktop/dev/macos/compose.yaml
docker compose -f "$compose" up -d
docker compose -f "$compose" logs --follow macos
```

Once QEMU is running, open its monitor in another terminal:

```bash
docker compose -f "$compose" attach --sig-proxy=false macos
```

At the `(qemu)` prompt, enter `change vnc password` and provide a local password
at its interactive prompt. Do not put a password in Compose, shell arguments or
source control. Set it again after every QEMU restart. Detach without stopping
the VM; signal forwarding is disabled for this attach command.

### Optional local password variable

The committed `.env.example` contains a **blank** `VFA_MACOS_VNC_PASSWORD`
placeholder, not a working password. For local storage, copy it to `.env.local`
only if that file does not already exist, restrict permissions to `0600`, then
fill in the value locally. Use at most eight ASCII characters; longer VNC
passwords do not add protection. The existing Git ignore rules exclude
`.env.local`, but it is still a plaintext file, not an encrypted secret store.

Neither Compose nor QEMU loads or applies this variable automatically. Enter its
value at the masked monitor prompt after each QEMU start. Never put the real
password in `.env.example`, Compose, shell arguments or a commit; never force-add
the local file.

### Install the guest manually

Connect your VNC client to **127.0.0.1, TCP port 5999**. This is QEMU's installer/
console display, not macOS Screen Sharing. VNC is password-protected but not TLS;
keep it on the trusted local host and do not expose or forward it to a network.

Use Disk Utility **inside the guest installer** to select/format only the blank
virtual macOS disk, never installer/boot media, and install macOS. Create a local
guest user; do not sign into an Apple ID or copy production credentials into this
third-party sandbox. The image's default virtual hardware identity is retained
across starts rather than regenerating it on every boot.

After installation, enable **Remote Login inside the guest** before using SSH:

```bash
ssh -p 50922 YOUR_GUEST_USER@127.0.0.1
```

The published SSH port forwards to the guest; it does not enable guest SSH for
you. No host repository, home, X11 socket, SSH keys, cloud configuration, Docker
socket or physical disks are mounted. Transfer only intentionally selected files
with guest SSH/SCP, or obtain a checkout inside the guest yourself.

## Stop and preserve state

Shut down macOS from inside the guest first, then remove the stopped container:

```bash
docker compose -f "$compose" down
```

The project-scoped `vm-data` named volume survives ordinary `down`. It contains
the guest disk, installer, boot scripts, OpenCore and firmware state. Back it up
while the VM is shut down. Do not use `down --volumes` or delete that volume unless
you intend to discard the VM. Do not change the image pin and blindly reuse old
boot files: the initial volume copy-up only occurs when the volume is empty.

## ARM64 and Metal reality check

`platform: linux/arm64` would select a different Linux wrapper, not create an
ARM64 Mac. `gpus: all` does not supply a macOS Metal driver. Apple-Silicon-backed
macOS VM runtimes need an actual Apple Silicon host. This file does not configure
experimental GPU passthrough/drivers and must not be used as ARM64/Metal evidence.

Primary references: [Docker-OSX source and options](https://github.com/sickcodes/Docker-OSX),
[Docker GPU support boundary](https://docs.docker.com/desktop/features/gpu/),
[Compose ports/devices](https://docs.docker.com/reference/compose-file/services/),
[named-volume copy-up](https://docs.docker.com/engine/storage/volumes/).
