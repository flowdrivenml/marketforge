//! Optional, synchronous diagnostics. Observers must bound their work and
//! keep collection failures local, independent of financial decisions.
pub trait Observe<T> {
    fn observe(&mut self, value: T);
}

/// Defer recording until the operation commits. Dropping an in-flight
/// mark or an elapsed sample discards it without reporting a success.
pub trait Timer {
    type Mark;
    type Sample;
    fn start(&mut self) -> Self::Mark;
    fn stop(&self, mark: Self::Mark) -> Self::Sample;
    fn record(&mut self, sample: Self::Sample);
}

/// A unit policy removes a single collection point.
impl<T> Observe<T> for () {
    fn observe(&mut self, _: T) {}
}

impl Timer for () {
    type Mark = ();
    type Sample = ();
    fn start(&mut self) {}
    fn stop(&self, _: ()) {}
    fn record(&mut self, _: ()) {}
}

/// Local indications only. Financial admission always belongs to the producer.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Signal {
    Connected,
    Activity,
    Progress,
    Stalled,
    Invalidated,
    Rejected,
    Disconnected,
}

/// Hooks around a synchronous frame pipeline. Marks may span protocol
/// work. Only delivered frames commit their timings and advance progress.
pub trait FrameMetrics {
    type Receipt;
    type Start;
    type Decoded;
    type Call;
    fn signal(&mut self, event: Signal);
    fn received(&mut self) -> Self::Receipt;
    fn begin(&mut self) -> Self::Start;
    fn decoded(&self, start: Self::Start) -> Self::Decoded;
    fn early(&mut self, rows: usize);
    fn calling(&mut self) -> Self::Call;
    fn delivered(
        &mut self,
        receipt: Self::Receipt,
        decoded: Self::Decoded,
        call: Self::Call,
        rows: usize,
    );
}

impl FrameMetrics for () {
    type Receipt = ();
    type Start = ();
    type Decoded = ();
    type Call = ();
    fn signal(&mut self, _: Signal) {}
    fn received(&mut self) {}
    fn begin(&mut self) {}
    fn decoded(&self, _: ()) {}
    fn early(&mut self, _: usize) {}
    fn calling(&mut self) {}
    fn delivered(&mut self, _: (), _: (), _: (), _: usize) {}
}
