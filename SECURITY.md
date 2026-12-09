# Security policy

## Reporting a vulnerability

Report vulnerabilities privately through [GitHub private vulnerability reporting](https://github.com/spnngl/speculaire/security/advisories/new). Do not open a public issue.

Include the version, the runtime (containerd or CRI-O) and its version, and the steps or input that trigger the problem. You will get a reply on the advisory, and credit in it unless you ask otherwise.

In scope: any way to start a container that the policy should reject, to make a node serve or accept content that does not match its digest, to read content without a node identity, or to read secrets from logs or metrics. The threat model, the trust boundaries and the risks we accept are in [`docs/security.md`](docs/security.md); an accepted risk listed there is not a vulnerability.

## Response times

As D247 in [`docs/decisions/build.md`](docs/decisions/build.md) sets them:

- **Acknowledgement** on the advisory within 7 days.
- **A fix, or a plan with its date,** within 30 days of the acknowledgement.
- **Disclosure:** a GitHub security advisory, with a CVE that GitHub assigns, once the fix is released.

## Supported versions

Which versions of speculaire, and of the runtimes and Kubernetes, get fixes: [`docs/support.md`](docs/support.md). Only the latest minor release gets fixes, security fixes included (D40). What a release may change, a fix included, is in [`docs/compatibility.md`](docs/compatibility.md). Releases are the [GitHub releases](https://github.com/spnngl/speculaire/releases), the first 0.1.0 (D228).
