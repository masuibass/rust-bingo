use rand::seq::SliceRandom;
use rand::thread_rng;
use std::fmt;
use std::io::{self, Write};

const SIZE: usize = 5;
const NUMBERS_PER_COLUMN: u8 = 15;
const TOTAL_NUMBERS: u8 = (SIZE as u8) * NUMBERS_PER_COLUMN; // 75

#[derive(Clone, Copy)]
struct BingoCell {
    number: Option<u8>,
    marked: bool,
}

struct BingoCard {
    cells: [[BingoCell; SIZE]; SIZE],
}

impl BingoCard {
    const CENTER: usize = SIZE / 2;

    fn new() -> Self {
        let mut rng = thread_rng();
        let default_cell = BingoCell { number: None, marked: false };
        let mut cells = [[default_cell; SIZE]; SIZE];

        for col in 0..SIZE {
            let mut candidates: Vec<u8> = (1..=NUMBERS_PER_COLUMN).collect();
            candidates.shuffle(&mut rng);

            let offset = (col as u8) * NUMBERS_PER_COLUMN;

            for (row, &base) in candidates.iter().take(SIZE).enumerate() {
                let is_center = row == Self::CENTER && col == Self::CENTER;
                cells[row][col] = BingoCell {
                    number: if is_center { None } else { Some(base + offset) },
                    marked: is_center,
                };
            }
        }

        Self { cells }
    }

    fn mark(&mut self, number: u8) -> bool {
        self.cells.iter_mut().flatten().any(|cell| {
            if cell.number == Some(number) {
                cell.marked = true;
                true
            } else {
                false
            }
        })
    }

    fn check_bingo(&self) -> bool {
        let is_row_complete = |row: usize| (0..SIZE).all(|col| self.cells[row][col].marked);
        let is_col_complete = |col: usize| (0..SIZE).all(|row| self.cells[row][col].marked);

        // 横・縦ライン
        (0..SIZE).any(|i| is_row_complete(i) || is_col_complete(i))
            // 斜めライン
            || (0..SIZE).all(|i| self.cells[i][i].marked)
            || (0..SIZE).all(|i| self.cells[i][SIZE - 1 - i].marked)
    }
}

impl fmt::Display for BingoCard {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "  B    I    N    G    O")?;
        writeln!(f, "-------------------------")?;

        for row in 0..SIZE {
            for col in 0..SIZE {
                let cell = &self.cells[row][col];
                match (cell.marked, cell.number) {
                    (true, Some(n)) => write!(f, "[{:>2}]", n)?,
                    (true, None) => write!(f, " [*]")?,
                    (false, Some(n)) => write!(f, " {:>2} ", n)?,
                    (false, None) => write!(f, "     ")?,
                }
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

struct BingoGame {
    cards: Vec<BingoCard>,
    called_numbers: Vec<u8>,
    current_index: usize,
}

impl BingoGame {
    fn new(num_players: usize) -> Self {
        let mut rng = thread_rng();

        let cards: Vec<BingoCard> = (0..num_players).map(|_| BingoCard::new()).collect();

        let mut called_numbers: Vec<u8> = (1..=TOTAL_NUMBERS).collect();
        called_numbers.shuffle(&mut rng);

        Self { cards, called_numbers, current_index: 0 }
    }

    fn call_next(&mut self) -> Option<(u8, Option<usize>)> {
        let number = *self.called_numbers.get(self.current_index)?;
        self.current_index += 1;

        self.cards.iter_mut().for_each(|card| { card.mark(number); });
        let winner = self.cards.iter().position(|card| card.check_bingo());

        Some((number, winner))
    }
}

fn wait_for_enter() {
    let mut input = String::new();
    io::stdout().flush().unwrap();
    io::stdin().read_line(&mut input).unwrap();
}

fn print_all_cards(game: &BingoGame) {
    print!("\x1B[2J\x1B[1;1H"); // 画面クリア
    for (i, card) in game.cards.iter().enumerate() {
        println!("=== プレイヤー {} ===", i + 1);
        println!("{}", card);
    }
}

fn main() {
    let num_players = 2;
    let mut game = BingoGame::new(num_players);

    print_all_cards(&game);
    println!("🎱 ビンゴ開始！ [Enter] で数字を呼びます\n");

    let mut call_count = 0;
    let mut called_history: Vec<u8> = Vec::new();

    loop {
        wait_for_enter();

        match game.call_next() {
            Some((number, winner)) => {
                call_count += 1;
                called_history.push(number);

                print_all_cards(&game);

                // 呼ばれた数字の履歴を表示
                print!("📢 呼ばれた数字: ");
                for n in &called_history {
                    print!("{} ", n);
                }
                println!("({} 個目)\n", call_count);

                if let Some(player_idx) = winner {
                    println!("🎉 ビンゴ！プレイヤー {} の勝利！", player_idx + 1);
                    break;
                }

                print!("[Enter] 次の数字...");
                io::stdout().flush().unwrap();
            }
            None => {
                println!("\n全ての数字を呼びましたが、ビンゴなし...");
                break;
            }
        }
    }
}
