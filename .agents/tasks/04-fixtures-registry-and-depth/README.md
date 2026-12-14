# Batch 04 — Fixtures, Registry and depth

## Objective and context

Acquire reproducible public market-data fixtures, index existing implementations and evidence, and establish storage-independent L2 contracts. This proposed plan requires execution approval.

Planning baseline `1178228f`. The [Batch 03 results](../03-protocols-and-verification/RESULT.md) and [independent review](../03-protocols-and-verification/REVIEW.md) cover implementation `f377f296`. Its protocol evidence is synthetic or local. Its persisted C01.1 example covers signed fixed cents only. Preserve those limits.

## References

[Roadmap](../ROADMAP.md) §§1–7, [platform](../../design/platform/repository-structure.md) §§3–5, 7, [component ownership](../../design/workshop/components/IMPLEMENTATION.md) §§1–5 and [SDK boundaries](../../design/workshop/sdk/IMPLEMENTATION.md) §§1–5, 7–8.

## Skills

`tasks` for planning only.

## Tasks and parallel execution

All roadmap prerequisites and additional integration inputs are available in source. Start all three assignments independently in isolated worktrees. Recheck external prerequisites at execution.

| Assignment | Completed inputs | Ownership |
|---|---|---|
| [B06 Native fixtures](01-native-fixtures.md) | B02, B04 including B01/B03, plus B05 for liveness | Workshop capture utility, acquisition policies, manifests and replay cases |
| [B08 Registry](02-registry.md) | B07, plus B09/B10 for evidence integration | Development Registry, declaration bridge, Forge migration and database checks |
| [D01 Depth contracts](03-depth-contracts.md) | C01, B03 | SDK depth contracts, component representations and focused probes |

## Coordination

- One integrator owns shared SDK exports, workspace and Live manifests, dependency versions, lockfile, shared documentation and joint tests. Owners supply isolated consumers. Coordinate catalog corrections with B06 and SDK Development changes with B08. B08 alone reserves the next core migration and serializes database checks.
- Agree on immutable fixture and revision references against existing B09/B10 types before wiring consumers. B06 emits external references without Registry access. B08 can use existing evidence. D01 uses independent examples without native data. Only combined checks wait for the relevant outputs.
- Keep reusable execution in `workshop/components/`, narrow contracts in SDK and canonical financial definitions in Shared. Use [canonical ownership](../../design/live/normalization/canonical-representations.md) §1 with the current path `engine/src/shared/`. Live composes selected components. Keep archived Live outside builds and all development tools outside production. Preserve independently selectable implementations and runtimes.

## Combined acceptance criteria

- [ ] Repeat affected Batch 03 checks, including interrupted I/O, scoped evidence rejection and compile probes. Exercise isolated and combined features, external SDK consumption, dependency-free default Live startup and normal/build dependency graphs.
- [ ] Demonstrate offline replay through the same protocol components used by Live, Registry discovery of a real B07 candidate with scoped evidence, and a static depth consumer. No production path requires captures, PostgreSQL or discovery.
- [ ] Verify affected historical behavior, formatting, static checks and documentation. Report exact revisions, commands, results, external artifacts and missing coverage. Only actual native captures count toward M02.

## Out of scope

Other roadmap assignments, production rollout, Builder resolution, trading, financial payload decoders, synchronized books and new storage algorithms.
