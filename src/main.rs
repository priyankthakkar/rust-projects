use rand::{rng, seq::SliceRandom};

#[derive(Debug)]
struct Card {
    suit: String,
    value: String,
    card: String,
}

#[derive(Debug)]
struct Deck {
    cards: Vec<Card>,
}

impl Deck {
    // Inherent implementation - associated function `new()`
    // Which is associated with contructor of `Deck` struct
    // Associated functions are not tied to specific instance
    fn new() -> Self {
        let suits = ["Hearts", "Spades", "Diamonds", "Clubs"];
        let values = ["Ace", "Two", "Three"];

        let mut cards = Vec::new();

        for suit in suits {
            for value in values {
                let card_in_deck = Card {
                    suit: String::from(suit),
                    value: String::from(value),
                    card: format!("{} of {}", value, suit),
                };
                cards.push(card_in_deck);
            }
        }

        Deck { cards }
    }
}
fn main() {
    let deck = Deck::new();
    println!("Here is your deck: {:#?}", deck);
}
