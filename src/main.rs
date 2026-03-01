use crate::camel_calc_strategy::CamelCostCalcStrategy;
use crate::observer::*;
use crate::plane_calc_strategy::PlaneCostCalcStrategy;
use crate::subject::*;
use crate::train_calc_strategy::TrainCostCalcStrategy;
use crate::travel_booking_context::TravelBookingContext;

use std::io;

pub mod camel_calc_strategy;
pub mod observer;
#[allow(nonstandard_style)]
pub mod plane_calc_strategy;
pub mod strategy;
pub mod subject;
pub mod train_calc_strategy;
pub mod travel_booking_context;

fn main() {
    println!("PART 1: STRATEGY");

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

    println!("PART 2: OBSERVER");

    let mut stock_exchange = StockExchange::new();

    stock_exchange.addObserver(Box::from(TraderObserver {}));
    stock_exchange.addObserver(Box::from(RobotObserver {}));
    stock_exchange.addObserver(Box::from(SuicidalGuyObserver {}));

    stock_exchange.setValue(342);
    println!("--------");
    stock_exchange.setValue(103);
    println!("--------");
    stock_exchange.setValue(34584);
    println!("--------");
    stock_exchange.setValue(23);
    println!("--------");
    stock_exchange.removeObserver(2);
    stock_exchange.setValue(9);
    println!("--------");
    stock_exchange.removeObserver(1);
    stock_exchange.setValue(343);
}
