use std::io::{self, Write};

struct Flashcard {
    question: String,
    answer: String,
}

impl Flashcard {
    fn new(question: String, answer: String) -> Flashcard {
        Flashcard {question, answer}
    }
}

fn main() {
    clear_terminal();
    let mut cards: Vec<Flashcard> = Vec::new();
    loop {
        println!("\n========================");
        println!("| Terminal Flashcards! |");
        println!("========================");
        println!("| 1. Add Card          |");
        println!("| 2. List Cards        |");
        println!("| 3. Quiz              |");
        println!("| 4. Quit              |");
        println!("========================");

        print!("> ");
        io::stdout().flush().expect("failed to flush stdout");

        let mut user_input = String::new();

        
        io::stdin()
        .read_line(&mut user_input)
        .expect("failed to read line");
    
        match user_input.trim() {
            "1" => add_card(&mut cards),
            "2" => {
                if list_cards(&cards) == -1 {
                    println!("\nThe deck of flashcards is empty.\nPlease add some flashcards before listing them.");
                }
            },
            "3" => {
                let quiz_score = quiz_cards(&cards);
                if quiz_score == -1 {
                    println!("\nThe deck of flashcards is empty.\nPlease add some flashcards before quizzing yourself.");
                }
            },
            "4" => {
                clear_terminal();
                println!("Thank you for using Flashcard CLI!");
                break;
            },
            _ => {
                clear_terminal();
                println!("\n\nThat is not a valid option.");
            },
        }
    }
}

// literally just clears the terminal
fn clear_terminal() {
    print!("\x1B[2J\x1B[1;1H");
    io::stdout().flush().expect("failed to flush stdout");
}

// adds a card to the deck of cards that is used throughout the whole program.
fn add_card(card_deck: &mut Vec<Flashcard>) {
    clear_terminal();
    println!("\n\nWhat is the question?");
    print!("> ");
    io::stdout().flush().expect("failed to flush stdout");

    let mut card_question = String::new();

    io::stdin()
        .read_line(&mut card_question)
        .expect("failed to read line");

    println!("\nWhat is the answer?");
    print!("> ");
    io::stdout().flush().expect("failed to flush stdout");

    let mut card_answer = String::new();

    io::stdin()
        .read_line(&mut card_answer)
        .expect("failed to read line");

    clear_terminal();
    if card_answer.trim().is_empty() && card_question.trim().is_empty() {
        println!("\nYou cannot create an empty flashcard.");
    } else if card_question.trim().is_empty() {
        println!("\nPlease provide a question.");
    } else if card_answer.trim().is_empty() {
        println!("\nPlease provide an answer.");
    } else {
        card_deck.push(Flashcard::new(
            card_question.trim().to_string(), 
            card_answer.trim().to_string(),
        ));
    }
}

// lists every card in the main flashcard deck
fn list_cards(card_deck: &[Flashcard]) -> i32 {
    clear_terminal();
    
    if card_deck.is_empty() {
        return -1;
    }

    for (index, card) in card_deck.iter().enumerate() {
        println!("\n\n===============");
        println!("Flashcard #{} of {}\n", index + 1, card_deck.len());
        println!("Q: {}", card.question);
        println!("A: {}", card.answer);
        println!("===============");
        println!("-- Enter: next --");
        let _ = io::stdin().read_line(&mut String::new());
        clear_terminal();
    }

    return 0;
}

fn quiz_cards(card_deck: &[Flashcard]) -> i32 {
    clear_terminal();
    if card_deck.is_empty() {
        return -1;
    } 
    
    let mut score = 0;
    let mut q_count = 0;
    for card in card_deck {
        q_count += 1;
        println!("\n\n===============");
        println!("Question #{} of {}", q_count, card_deck.len());
        println!("Question: {}", card.question);
        println!("===============\n");

        println!("What is the answer to this flashcard?");

        print!("> ");
        io::stdout().flush().expect("failed to flush stdout");

        let mut quiz_answer = String::new();

        io::stdin()
            .read_line(&mut quiz_answer)
            .expect("failed to read line");
        
        if quiz_answer.trim().eq_ignore_ascii_case(&card.answer) {
            score += 1;
            println!("\nCorrect!");
        } else {
            println!("\nIncorrect. The answer is: {}", card.answer);
        }
        if q_count == card_deck.len() {
            println!("You got {} out of {} questions right!", score, card_deck.len());
        }
        println!("-- Enter: next --");
        let _ = io::stdin().read_line(&mut String::new());
        clear_terminal();
        
    }
    return score;
}