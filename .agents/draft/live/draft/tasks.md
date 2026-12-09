| Domain | Existing responsibility | New architectural ownership |
|---|---|---|
| General configuration | Deployment, resources, processing, publication, observability | Live deployment, Builder and component configuration, depending on the parameter |
| Exchange profiles | Native connectivity and protocol capabilities | Exchange-specific declarations and component configuration |
| Financial formats | Native message interpretation and normalization | Decoder, normalization and integrity contracts |
| Persistent stream definitions | Instruments, requested streams and dependencies | Input for logical pipeline composition |



| Integrity | Trade integrity | Deduplication, continuity, coverage evaluation |
| Integrity | Depth synchronization | Snapshot bridging, sequence validation, generation fencing |
| Recovery | Trade recovery | Historical pagination, reconciliation |
| Recovery | Depth recovery | REST resynchronization, WebSocket snapshot recovery |
| Analytics | Merge and Convert | Existing derived financial operations |
| Infrastructure | Publication | Serialization, Unix sockets, delivery policies |
| Infrastructure | Recording | Batching, persistence and commitment |
| Observability | Instrumentation | Metrics, latency measurement, logging |


