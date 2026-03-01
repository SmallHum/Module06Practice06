use crate::strategy::*;

pub struct TravelBookingContext {
    cost_calc_strategy: Box<dyn ICostCalcStrategy>,
}

impl TravelBookingContext {
    pub fn new(cost_calc_strategy: Box<dyn ICostCalcStrategy>) -> Self {
        Self {
            cost_calc_strategy: cost_calc_strategy,
        }
    }

    pub fn setStrategy(&mut self, new_strategy: Box<dyn ICostCalcStrategy>) {
        self.cost_calc_strategy = new_strategy;
    }

    pub fn calcCost(&self, tariff_cost: i32, people_count: i32) -> i32 {
        return self.cost_calc_strategy.calcCost(tariff_cost, people_count);
    }
}
