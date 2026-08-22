use crate::utils::read_input;
use crate::items::Item;

pub struct Card {
    pub level : i32,
    pub name : String,
    pub hp : i32,
    pub hp_max : i32,
    pub attack : i32,
    pub defense : i32,
    pub speed : i32,
    pub inventory: Vec<Item>,
    pub special_points : i32,
    pub is_invulnerable : i32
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
            defense : 13,
            speed : 7,
            inventory : vec![],
            special_points : 1,
            is_invulnerable : 0
        }
    }

    pub fn take_damage(&mut self, damage: i32) {
        self.hp = self.hp.saturating_sub(damage);
    }

    pub fn is_alive(&self) -> bool {
        
        if self.hp > 0 {
            return true
        }

        false
    }
}