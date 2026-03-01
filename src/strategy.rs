// it's interface in rust
pub trait ICostCalcStrategy {
    fn calcCost(&self, tariff_cost: i32, people_count: i32) -> i32;
}
