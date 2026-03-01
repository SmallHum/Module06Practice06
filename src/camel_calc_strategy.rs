use crate::strategy::ICostCalcStrategy;

// you can't have a static field here, but i also don't want any magic words
static BASE_COST: i32 = 600;
static COST_FOR_CAMEL_FOOD_AND_WATER: i32 = 5000;

pub struct CamelCostCalcStrategy {}

impl ICostCalcStrategy for CamelCostCalcStrategy {
    fn calcCost(&self, tariff_cost: i32, people_count: i32) -> i32 {
        people_count * BASE_COST + tariff_cost + COST_FOR_CAMEL_FOOD_AND_WATER
    }
}
