use marketforge_http::Response;
use marketforge_recovery::{Budget, Cost};

pub struct Allowance(pub u16);
impl Budget for Allowance {
    fn reserve(&mut self, cost: Cost<'_>) -> bool {
        let Some(left) = self.0.checked_sub(cost.weight) else {
            return false;
        };
        self.0 = left;
        true
    }
    fn status(&mut self, _: Cost<'_>, _: u16) {}
    fn response(&mut self, _: Cost<'_>, _: &Response<Vec<u8>>) {}
}
