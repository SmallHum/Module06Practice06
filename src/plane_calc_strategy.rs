use crate::strategy::ICostCalcStrategy;

// you can't have a static field here, but i also don't want any magic words
static BASE_COST: i32 = 35000;

pub struct PlaneCostCalcStrategy {}

impl ICostCalcStrategy for PlaneCostCalcStrategy {
    fn calcCost(&self, tariff_cost: i32, people_count: i32) -> i32 {
        // vot takaya podlyanochka daaa
        people_count * BASE_COST * tariff_cost
    }
}
