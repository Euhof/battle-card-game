use crate::utils::read_input;
use crate::items::Item;

pub struct Card {
    pub level : u32,
    pub name : String,
    pub hp : u32,
    pub hp_max : u32,
    pub attack : u32,
    pub defense : u32,
    pub speed : i32,
    pub inventory: Vec<Item>
}

impl Card{
    pub fn new() -> Self {
        let name = read_input("Write the card name: ");

        Self {
            level : 1,
            name,
            hp : 104,
            hp_max : 104,
            attack : 30,
            defense : 6,
            speed : 7,
            inventory : vec![]
        }
    }

    pub fn take_damage(&mut self, damage: u32) {
        self.hp = self.hp.saturating_sub(damage);
    }

    pub fn is_alive(&self) -> bool {
        
        if self.hp > 0 {
            return true
        }

        false
    }
}