use crate::observer::Observer;
use std::vec::Vec;

pub trait Subject {
    fn addObserver(&mut self, observer: Box<dyn Observer>);
    fn removeObserver(&mut self, index: usize);
    fn setValue(&mut self, new_value: i32);
}

pub struct StockExchange {
    value: i32,
    subscribers: Vec<Box<dyn Observer>>,
}

impl StockExchange {
    pub fn new() -> Self {
        Self {
            value: 0,
            subscribers: Vec::new(),
        }
    }
}

impl Subject for StockExchange {
    fn addObserver(&mut self, observer: Box<dyn Observer>) {
        self.subscribers.push(observer);
    }

    // da koroche vot tak da i cho
    // 20 minut ostalos' do dedlayna
    fn removeObserver(&mut self, index: usize) {
        self.subscribers.remove(index);
    }

    fn setValue(&mut self, new_value: i32) {
        self.value = new_value;
        for obs in &mut self.subscribers {
            obs.react(new_value);
        }
    }
}
