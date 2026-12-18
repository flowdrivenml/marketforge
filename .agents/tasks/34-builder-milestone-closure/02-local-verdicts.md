# 02 · Complete read-only inspection across supported exact suites

**Verified on local main.** See the [execution result](RESULT.md).

**Gate P1; H05.** Own the read-only inspection surface in Builder and its matching tests. Preserve the existing shared-trio entry point. Use [Conformance §§9.1–2, 11–12](../../design/workshop/conformance/DESIGN.md) and [Builder §11](../../design/workshop/builder/DESIGN.md). The [batch graph](README.md) assigns v2 case production to 04.

B09 already stores paired, recovery and trade observations. The shared-trio inspector alone provides a current-obligation report. Factor the existing exact matching operation for these real callers. Use each ordinary verifier's fresh-session, peer-free lookup before and after archive reads. Retain the verifier's own adapter/helper hash, ordered subjects, controls, effective invocation and environment. Do not accept caller-asserted case lists as authority.

- [x] Cover paired depth, recovery, hybrid trades, dedicated trio and shared trio via their own typed entry points. Report current obligations, every supplied matching attempt (including adverse/error), unmatched obligations and valid outside receipts deterministically. Keep the 256-receipt bound, checksum, duplicate, cancellation and drift refusals.
- [x] One real paired or recovery round trip plus Batch 33's shared-trio control suffices for cross-family integration. Use transaction doubles for remaining scope shapes. With an archived pass, fresh lookup must miss, fresh completion must actually execute missing cases, and subsequent warm completion must start zero peers. Inspection performs zero peer runs and zero archive writes. No change to Registry, archive discovery or schema.
- [x] Verify legacy archive retry/rollback and earlier failed attempt followed by forced pass. If 04 introduces v2 during this batch, include it in the final supported-suite inventory and add its inspection call after 04. Retain H05 at 0.75 if any admitted exact suite lacks this evidence.
