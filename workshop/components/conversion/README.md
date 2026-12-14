# Exact quantity conversions

Bind a trusted instrument revision, wire denomination and applicable price
in the consuming component. Use `convert` for nonnegative amounts or
`Ratio::sum` for split liquidity before conversion. Contract size is the
positive amount of base or quote per contract. Crossing base and quote
requires a strictly positive price in quote per base. Specify a resolved
wire unit to request conversion. Unresolved native amounts can only pass
through.

The helper cancels common factors using checked i128 arithmetic and returns
an exact scientific token. Overflow or a recurring decimal is an error.
The selected [numeric decoder](../numerical/README.md) still checks exact
scale, tick and range. Callers can bypass this path for native quantities.
No exchange, price selection, side interpretation or instrument lookup is
embedded in the arithmetic.
