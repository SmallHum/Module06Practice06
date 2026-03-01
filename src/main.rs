use crate::camel_calc_strategy::CamelCostCalcStrategy;
use crate::plane_calc_strategy::PlaneCostCalcStrategy;
use crate::strategy::ICostCalcStrategy;
use crate::train_calc_strategy::TrainCostCalcStrategy;
use crate::travel_booking_context::TravelBookingContext;

use std::io;

pub mod camel_calc_strategy;
#[allow(nonstandard_style)]
pub mod plane_calc_strategy;
pub mod strategy;
pub mod train_calc_strategy;
pub mod travel_booking_context;

fn main() {
    let strategy_1: TrainCostCalcStrategy = TrainCostCalcStrategy {};
    let strategy_2: CamelCostCalcStrategy = CamelCostCalcStrategy {};
    let strategy_3: PlaneCostCalcStrategy = PlaneCostCalcStrategy {};

    let mut context: TravelBookingContext = TravelBookingContext::new(Box::from(strategy_1));

    println!("COST FROM TRAIN: {}", context.calcCost(3434, 13));

    context.setStrategy(Box::from(strategy_2));

    println!("COST FROM CAMEL: {}", context.calcCost(3434, 13));

    context.setStrategy(Box::from(strategy_3));

    // a tut podlyanochka nebolshaya budet dorozhe
    println!("COST FROM PLANE: {}", context.calcCost(3434, 13));
}
