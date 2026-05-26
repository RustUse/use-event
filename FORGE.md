# Forge Strategy

GitHub is the canonical write target for `RustUse/use-event`.

Mirrors may be added later for availability and contributor access, but crates.io publishing and release authority stay with the canonical repository. Mirror workflows must not receive publish tokens.

## Contribution Flow

Contributions may originate from supported public forges after mirrors exist. Before merge and release, accepted changes are brought into the canonical GitHub repository with authorship preserved where practical.

## Sync Model

- GitHub `main` mirrors outward.
- Tags mirror outward.
- crates.io publishing runs only from the canonical release path.
- Mirror issues or merge requests may be referenced from canonical pull requests.
