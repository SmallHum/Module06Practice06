use crate::strategy::ICostCalcStrategy;

// you can't have a static field here, but i also don't want any magic words
static BASE_COST: i32 = 1000;

pub struct TrainCostCalcStrategy {}

impl ICostCalcStrategy for TrainCostCalcStrategy {
    fn calcCost(&self, tariff_cost: i32, people_count: i32) -> i32 {
        people_count * BASE_COST + tariff_cost
    }
}
