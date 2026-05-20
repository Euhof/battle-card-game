use crate::card::Card;

mod utils;
mod card;
mod battle;
mod items;

fn main() {

    let nome: String = String::from("MALDOSO");
    let mut card: Card = Card::new();
    let mut enemy: Card = Card {
        level: 1,
        name: nome,
        hp : 104,
        hp_max : 104,
        attack : 35,
        defense : 13,
        speed : 7
    };

    battle::round_fight(&mut card, &mut enemy);

}
