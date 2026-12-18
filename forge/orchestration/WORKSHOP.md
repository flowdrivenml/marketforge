# Inspect Workshop history

Use a verified Forge registry with core migrations 25–27. Forge queries
the recorded data directly. Inspection requires neither the Workshop
package nor a local compiler.

## Follow a verification

1. Run `mf workshop components --testing` or open **Workshop → Components**
   in the testing workspace. A registered row represents one compiler,
   configuration and capability binding. Its timestamp belongs to the source
   revision. An unbound revision uses the revision digest as its row ID.
2. Select a row and press **Enter** for its declaration, contract, version,
   requirements, source and build metadata. In the CLI, append `--id ID`
   with the full row ID. Verify the registry UUID against the original
   inspection when repeating a command.
3. Use **F2 → Search validation by binding** or
   `mf workshop validation --testing --search BINDING`. Compare the
   verification UUID, fixture, suite, requirement and configuration.
   Clear the search to include results without registered bindings.
4. In **Validation**, use **F2 → Search benchmarks by verification** or
   `mf workshop benchmarks --testing --search UUID`. Check the exact
   verification UUID in the sample, then inspect the workload, backend,
   boundary, unit and recorded conditions before interpreting a mean.

A historical pass cannot establish current eligibility. A missing sample
does not imply a failed check. Forge never starts validation, measurement,
discovery or compilation while browsing these records.

## Paging and recovery

Search matches a case-insensitive literal substring of identifiers,
implementation, contract, state and summary. Inspect links by their full
identifiers. Results are ordered by newest timestamp and then ascending
record ID. **PgUp** and **PgDn** page through the results. CLI pages default
to 25 records. Use `--limit` from 1 to 100 and `--offset` from zero.
Concurrent appends may shift later pages. Inspect an exact ID without
search or offset to retrieve a single record.

Use `mf --json workshop validation --testing` for the registry UUID,
records and next offset. Each record's evidence is absent on list pages.
Detail includes up to 65,536 characters of display text with terminal
controls removed, common credentials masked and oversized or unparseable evidence
omitted in full. Treat this as a display projection. Preserve the original
registry records for reproducibility.

If the registry is unavailable, check the selected environment, database
access and migration state. Refresh with **Ctrl+R**. When the registry
identity changes, reopen the intended workspace before inspecting
records. A database failure is distinct from an empty search.

## Inspect a saved plan

Save a [Builder decision](../../workshop/builder/README.md#save-a-pre-build-decision)
under `target/workshop/plans` in the selected workspace. Use an ASCII
alphanumeric first character, up to 95 more letters, digits, dots,
underscores or hyphens, and a final `.json`. Keep the original canonical
`Plan.snapshot()` bytes. Reformatting or adding a newline invalidates the
file. This view accepts regular files through 256 KiB and scans up to
4,096 directory entries. It reports incomplete scans.

Open **Instances → Plans**, filter by filename and press **Enter**.
Alternatively, use the local commands below. The listing needs only Forge.
Opening a plan needs a compatible Workshop package on the Python import
path. Neither step uses registry credentials or starts a build.

```sh
mf workshop plans --search pair
mf --json workshop plans --id pair.json
```

Check the decision, resource use against the requested ceilings and
the reasons for any rejection. The CLI exit status describes successful
inspection. Read `inspection.decision` for the actual decision.
An `experimental` plan may have declared or unresolved requirements.
An `incompatible` plan reports which constraints prevented admission.
The view displays at most 128 findings plus an omission notice and
shortens long reasons. Consult the saved plan for the complete record.

If the file changed after listing, press **Ctrl+R** and review the new
snapshot digest. A malformed plan or a changed derived decision must be
exported again from the owner. Successful inspection establishes internal
consistency only. Use fresh Builder resolution before building or reusing
an artifact.
