//! Development-only, local subjects. Each suite uses the exported constructor.
use super::export;
use marketforge_declarations::Declaration;
use marketforge_execution::paper::{Direct, MAX_EVENTS, MAX_ORDERS, Paper, Plan, Policy, Reprice};
use marketforge_spectra::{Bars, Sampling};
use serde_json::{Value, json};
use std::num::NonZeroU64;

fn bars() -> (Value, Bars) {
    let sampling = Sampling::Ticks;
    let threshold = const { NonZeroU64::new(2).unwrap() };
    let binding = Declaration {
        implementation: "marketforge-spectra.bars",
        version: "1",
        contract: "spectra.trade_bars",
        revision: "1",
        requirements: &["BAR.1", "BAR.2"],
        representation: "fixed_i64_base",
        constraints: &[
            "single_stream",
            "individual_trades",
            "nondecreasing_event_ns",
        ],
        configuration: json!({"sampling":sampling,"threshold":threshold}),
        capabilities: json!({"whole_trades":true,"partial_tail":true}),
    };
    (
        export(
            binding,
            "spectra",
            "Bars::new",
            "ordered",
            &json!({"sampling":"marketforge_spectra::Sampling","threshold":"NonZeroU64"}),
            &json!({}),
        ),
        Bars::new(sampling, threshold),
    )
}

fn paper<P: Policy>(
    implementation: &'static str,
    constructor: &str,
    policy: P,
) -> Result<(Value, Paper<P>), String> {
    let plan = Plan {
        goal: 10,
        max_position: 10,
        max_price: 110,
        latency_ms: 1,
        fee_bps: 10,
    };
    let subject = Paper::new(plan, policy).map_err(|error| format!("{error:?}"))?;
    let binding = Declaration {
        implementation,
        version: "1",
        contract: "execution.spot_paper",
        revision: "1",
        requirements: &["PAPER.1", "PAPER.2"],
        representation: "integer_spot_buy",
        constraints: &[
            "local_only",
            "flat_start",
            "increasing_event_ms",
            "nondecreasing_available_ms",
        ],
        configuration: json!({
            "goal":plan.goal,"max_position":plan.max_position,"max_price":plan.max_price,
            "latency_ms":plan.latency_ms,"fee_bps":plan.fee_bps,
        }),
        capabilities: json!({"max_events":MAX_EVENTS,"max_orders":MAX_ORDERS}),
    };
    Ok((
        export(
            binding,
            "paper",
            constructor,
            "ordered",
            &json!({"plan":"marketforge_execution::paper::Plan"}),
            &json!({}),
        ),
        subject,
    ))
}

fn direct() -> Result<(Value, Paper<Direct>), String> {
    paper("marketforge-execution.direct", "Paper<Direct>::new", Direct)
}

fn reprice() -> Result<(Value, Paper<Reprice>), String> {
    paper(
        "marketforge-execution.reprice",
        "Paper<Reprice>::new",
        Reprice,
    )
}

pub fn bindings() -> Result<[Value; 3], String> {
    Ok([bars().0, direct()?.0, reprice()?.0])
}

#[cfg(test)]
mod cases {
    use super::*;
    use marketforge_execution::paper::{Action, Event, Signal, State};
    use marketforge_spectra::{Error, Side, Tick};

    const BUY: Tick = Tick {
        time_ns: 7,
        price: 105,
        quantity: 3,
        side: Side::Buy,
    };

    #[test]
    fn close() {
        let (_, mut subject) = bars();
        assert_eq!(subject.push(BUY), Ok(None));
        let sell = Tick {
            time_ns: 9,
            price: 103,
            quantity: 4,
            side: Side::Sell,
        };
        let row = subject.push(sell).unwrap().unwrap();
        assert_eq!(
            (row.first_ns, row.last_ns, row.available_ns),
            (7, 9, Some(9))
        );
        assert_eq!(
            (row.open, row.high, row.low, row.close),
            (105, 105, 103, 103)
        );
        assert_eq!(
            (row.ticks, row.volume, row.delta, row.notional),
            (2, 7, -1, 727)
        );
        assert_eq!(subject.partial(), None);
    }

    #[test]
    fn order() {
        let (_, mut subject) = bars();
        assert_eq!(subject.push(BUY), Ok(None));
        let tail = subject.partial().unwrap();
        assert_eq!((tail.ticks, tail.available_ns), (1, None));
        assert_eq!(subject.push(Tick { time_ns: 6, ..BUY }), Err(Error::Time));
        assert_eq!(subject.partial(), Some(tail));
    }

    fn quote(time_ms: u64, ask: u32) -> Event {
        Event {
            time_ms,
            available_ms: time_ms,
            ask,
            size: 10,
            signal: Signal::Quote,
        }
    }

    fn fills<P: Policy>(mut subject: Paper<P>, expected: u64, actions: &[Action]) {
        for row in [
            quote(0, 100),
            quote(1, 101),
            quote(2, 101),
            quote(3, 101),
            quote(4, 99),
        ] {
            subject = subject.admit(row).unwrap();
        }
        let outcome = subject.finish().unwrap();
        assert_eq!(outcome.status, State::Filled);
        assert_eq!(
            (
                outcome.filled,
                outcome.reserved,
                outcome.spent,
                outcome.fee_1e4
            ),
            (10, 0, expected, u128::from(expected) * 10)
        );
        assert!(
            outcome
                .trace
                .iter()
                .map(|row| row.action)
                .eq(actions.iter().copied())
        );
    }

    fn uncertain<P: Policy>(subject: Paper<P>) {
        let lost = Event {
            signal: Signal::LosePlacement,
            ..quote(0, 100)
        };
        let outcome = subject
            .admit(lost)
            .unwrap()
            .admit(quote(1, 99))
            .unwrap()
            .finish()
            .unwrap();
        assert_eq!(outcome.status, State::Uncertain);
        assert_eq!(
            (
                outcome.filled,
                outcome.reserved,
                outcome.spent,
                outcome.fee_1e4
            ),
            (0, 10, 0, 0)
        );
        assert!(
            outcome
                .trace
                .iter()
                .map(|row| row.action)
                .eq([Action::Place, Action::Uncertain])
        );
    }

    #[test]
    fn direct_fill() {
        fills(direct().unwrap().1, 990, &[Action::Place, Action::Fill]);
    }

    #[test]
    fn reprice_fill() {
        use Action::*;
        fills(
            reprice().unwrap().1,
            1010,
            &[Place, Cancel, Cancelled, Place, Fill],
        );
    }

    #[test]
    fn direct_lost() {
        uncertain(direct().unwrap().1);
    }

    #[test]
    fn reprice_lost() {
        uncertain(reprice().unwrap().1);
    }
}
