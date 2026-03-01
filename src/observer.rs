pub trait Observer {
    fn react(&mut self, new_value: i32);
}

pub struct TraderObserver;

impl Observer for TraderObserver {
    fn react(&mut self, new_value: i32) {
        println!("TRADER: STOCK IS {} NOW", new_value);
    }
}

static STOCK_GOOD_ENOUGH: i32 = 100;

pub struct RobotObserver {}

impl Observer for RobotObserver {
    fn react(&mut self, new_value: i32) {
        println!("ROBOT: STOCK IS {} NOW", new_value);
        if new_value >= STOCK_GOOD_ENOUGH {
            println!("SELLING");
        } else {
            println!("BUYING");
        }
    }
}

pub struct SuicidalGuyObserver {}

impl Observer for SuicidalGuyObserver {
    fn react(&mut self, new_value: i32) {
        println!("SUICIDAL GUY: STOCK IS {} NOW", new_value);
        if new_value >= STOCK_GOOD_ENOUGH {
            println!("YOO LESGOO!!");
        } else {
            println!("I'M GOING TO KILL MYSELF...");
        }
    }
}
