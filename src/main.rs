// row major
type Board<const W: usize, const H: usize> = [[char; W]; H];

type B = Board<20, 20>;

fn print_board(b: &B) {
    print!("{e}[2J", e = 27 as char);
    for row in b {
        for elem in row {
            print!("{elem}");
        }
        println!();
    }
}

fn main() {
    let b = [['#'; 20]; 20];
    print_board(&b);
}
