use std::{io::{self, Write}};
use colored::Colorize;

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
        println!("| {} |", "Terminal Flashcards!".green().bold());
        println!("========================");
        println!("| 1. Add Card          |");
        println!("| 2. List Cards        |");
        println!("| 3. Quiz              |");
        println!("| 4. {}              |", "Quit".red());
        println!("========================");

        let user_input = prompt();
    
        match user_input.as_str() {
            "1" => add_card(&mut cards),
            "2" => {
                if !list_cards(&cards) {
                    println!("\nThis deck of flashcards is {}.\nPlease add some flashcards before listing them.", "empty".red().bold());
                }
            },
            "3" => {
                if let None = quiz_cards(&cards) {
                    println!("\nThis deck of flashcards is {}.\nPlease add some flashcards before quizzing yourself.", "empty".red().bold());
                }
            },
            "4" => {
                clear_terminal();
                println!("\nThank you for using Flashcard CLI!");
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
    let card_question = prompt();

    println!("\nWhat is the answer?");
    let card_answer = prompt();

    clear_terminal();
    if card_answer.is_empty() && card_question.is_empty() {
        println!("\nYou cannot create an empty flashcard.");
    } else if card_question.is_empty() {
        println!("\nPlease provide a question.");
    } else if card_answer.is_empty() {
        println!("\nPlease provide an answer.");
    } else {
        card_deck.push(Flashcard::new(
            card_question.to_string(), 
            card_answer.to_string(),
        ));
    }
}

// lists every card in the main flashcard deck
fn list_cards(card_deck: &[Flashcard]) -> bool {
    clear_terminal();
    
    if card_deck.is_empty() {
        return false;
    }

    for (index, card) in card_deck.iter().enumerate() {
        println!("\n\n===============");
        println!("Flashcard #{} of {}\n", index + 1, card_deck.len());
        println!("Q: {}", card.question);
        println!("A: {}", card.answer);
        println!("===============");
        println!("{}", "-- Enter: next --".dimmed().bold());
        let _ = io::stdin().read_line(&mut String::new());
        clear_terminal();
    }

    return true;
}

fn quiz_cards(card_deck: &[Flashcard]) -> Option<usize> {
    clear_terminal();
    if card_deck.is_empty() {
        return None;
    } 
    
    let mut score = 0;
    for (index, card) in card_deck.iter().enumerate() {
        println!("\n\n===============");
        println!("Question #{} of {}", index + 1, card_deck.len());
        println!("Question: {}", card.question);
        println!("===============\n");

        println!("What is the answer to this flashcard?");

        let quiz_answer = prompt();
        
        if quiz_answer.eq_ignore_ascii_case(&card.answer) {
            score += 1;
            println!("\n{}", "Correct!".green().bold());
        } else {
            println!("\n{} The answer is: {}", "Incorrect.".red().bold(), card.answer.green());
        }
        if index + 1 == card_deck.len() {
            println!("You got {} out of {} questions right!", score, card_deck.len());
        }
        println!("{}", "-- Enter: next --".dimmed().bold());
        let _ = io::stdin().read_line(&mut String::new());
        clear_terminal();
        
    }
    return Some(score);
}

fn prompt() -> String {
    print!("{} ", ">".dimmed().bold());
    io::stdout().flush().expect("failed to flush stdout");

    let mut s = String::new();

    io::stdin()
        .read_line(&mut s)
        .expect("failed to read line");

    return s.trim().to_string();
}