# Reopen a reviewed Data selection

Use this workflow to keep a notebook tied to a specific publication,
instrument and interval. A project can be opened locally. Running a
generated Data setup cell also requires access to the registry and
files used during review.

## Create the notebook

1. Set up the [Lab environment](getting-started.md) and create a
   [project](notebooks.md). Choose the intended registry in the Forge
   workspace.
2. In **Data → Merged**, select one publication and open **Use in
   Research**. In the member list, select an individual-trade stream.
   Verify the instrument namespace, instrument ID, exchange and stream
   ID. A merged publication can contain other instruments and event kinds.
3. Choose the project and the built-in `exploration` template. Provide a
   new notebook name. Select `event_timestamp_ns` and enter start and end
   in nanoseconds. The end timestamp is excluded.
4. Choose **Preview**. Check the registry UUID, project, template, member
   and interval. Choose **Create** only after review. This writes the
   notebook without starting JupyterLab or running cells.
5. In **Lab → Notebooks**, open the project in JupyterLab. Inspect and
   run the first cell. It reopens the project and checks the recorded
   dataset membership against the selected registry.

## Verify the scope

For a single merged member, unpack the selection in a new cell.

```python
project = research_project
((rows,),) = research_inputs
print(project.project.id)
print(rows.source, rows.request)
print(rows.head(3))
```

Check the values against the preview before computing features. A
request can yield no rows even if other members have events in that
interval. File coverage describes the publication and can extend
beyond the requested bounds.

For example, consider one individual-trade stream with prices exact
to two decimal places and base quantities exact to three. After
[installing the local Spectra engine](replay.md), make a one-trade bar
for each execution. Confirm that the feed reports aggressor side and
individual executions before using this adapter.

```python
from forge.features import workloads
from forge.features.trades import individual_trades

request = individual_trades(
    rows, price_scale=2, quantity_scale=3, sampling="ticks", threshold=1
)
receipt = await workloads.run(project.paths, "spectra", request)
print(receipt["input_sha256"], receipt["executable_sha256"])
print(receipt["report"]["bars"][:3])
```

Keep these digests and the study definition when continuing a
[local study](studies.md). Pass `inputs=(rows,)` to `prepare` when
publishing a local result so its input evidence includes the reviewed
registry, member and half-open request. Selected trial registration
is a separate action. A comparison can show matching inputs without
establishing independent reproduction.

## Recover after a change

Restarting the kernel clears variables. Rerun the setup cell and check
the request before resuming the pinned study. If reopening fails,
check access to the original registry, project UUID and files. If
membership changed, start a new review. Keep the existing notebook
and its original study evidence intact.
