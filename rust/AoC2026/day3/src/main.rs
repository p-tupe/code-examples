use std::io::{Read, stdin};

fn main() {
    let mut input = String::new();
    stdin().read_to_string(&mut input).unwrap();
    println!("{}", squares(&input));
}

fn squares(input: &str) -> i32 {
    let mut total = 0;

    let board: Vec<Vec<bool>> = input
        .split_whitespace()
        .map(|row| row.chars().map(|c| c == '#').collect())
        .collect();
    let row_len = input.find('\n').unwrap();

    for r in 0..row_len - 1 {
        for c1 in 0..row_len - 1 {
            if board[r][c1] {
                for c2 in c1 + 1..row_len {
                    if board[r][c2] {
                        let d = c2 - c1;
                        if d + r > row_len - 1 {
                            continue;
                        } else if board[d + r][c1] && board[d + r][c2] {
                            total += 1
                        }
                    }
                }
            }
        }
    }

    total
}

#[cfg(test)]
mod test {
    use crate::squares;

    #[test]
    fn test_one() {
        let input = "#...#\n.....\n.....\n.....\n#...#";
        assert_eq!(squares(input), 1);
        let input = ".#..#\n.....\n.....\n.#..#\n.....";
        assert_eq!(squares(input), 1);
        let input = ".....\n.....\n.##..\n.##..\n.....";
        assert_eq!(squares(input), 1);
        let input = "#.###\n.##.#\n##.##\n.#.#.\n.##.#";
        assert_eq!(squares(input), 1);
    }

    #[test]
    fn test_two() {
        let input = "#..#\n.##.\n.##.\n#..#";
        assert_eq!(squares(input), 2);
        let input = "#...#\n.....\n..#.#\n.....\n#.#.#";
        assert_eq!(squares(input), 2);
        let input = "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#";
        assert_eq!(squares(input), 2);
        let input = ".##..\n.##.#\n.....\n#.##.\n..##.";
        assert_eq!(squares(input), 2);
    }

    #[test]
    fn test_all() {
        let input = "#####\n#####\n#####\n#####\n#####";
        assert_eq!(squares(input), 30);
    }
}
