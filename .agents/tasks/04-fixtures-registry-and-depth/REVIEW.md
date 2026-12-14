# Batch 04 independent review

Baseline `06d069ca4c6ca99de81dd65e3e9860bfc6a8d77f`. Integrated implementation `03730baadd26444a8f977362b0b2f7b2162a60df`. All three reviewers accepted their implementation scopes. Native coverage remains partial as described in [the results](RESULT.md).

## B06

- REV-F1. An uncorrelated native error could disappear when no acknowledgment was pending. `17048c06` retains error codes independently and makes earlier captures auditable without rewriting them.
- REV-F2. A failed storage sink could allow sibling acquisitions to continue. The same change cancels sibling operations and leaves interrupted journals without a completed matrix. A local peer regression covers this failure.
- REV-F3. The extended single-stream window inherited a shorter idle timeout. `03730baa` aligns the timeout with the selected window and preserves earlier acknowledgment and heartbeat deadlines. The reviewer reran all 12 fixture tests and checked the fifth run against manifest hashes, ordering and recorded outcomes.
- The reviewer checked the earlier 363 attempts across three formats. The final Gate sample confirms two complete updates before an I/O or protocol failure. Its cause and sustained five-minute operation remain unverified.

## B08

- REV-R1. Boolean and integer profile values could compare equal. Typed canonical comparisons now reject that mismatch in Registry and benchmark evidence.
- REV-R2. Provider shadowing or ambiguous historical identities could associate evidence with the wrong declaration. Ambiguous matches now fail closed and retain the original evidence.
- Accepted at `516253cf`. Independent offline review covered 336 configuration entries and 12 artifact hashes. The integrator performed the guarded testing-database checks separately.

## D01

Accepted at `2386f4ea` after 50 independent checks including Shared comparisons and compiler probes. Callers must provide accurate instrument and unit metadata. The contracts keep exchange integrity and recovery outside storage. The integrator verified the additional static Live consumer at `d47681cc` in the combined suite.
