/*
Create a new `about_me` project with the `cargo new` command.

Using the `println!` macro, output 3 sentences about yourself.
Feel free to invoke the macro multiple times.

From the Terminal, compile the `main.rs` file inside the `src`
folder with the Rust compiler, then manually run the executable.

From the Terminal, compile the project with the Cargo tool, then
manually run the executable.

From the Terminal, compile and run the project with a single
Cargo command.

Check your program for errors with `cargo check`.

Add a comment at the top of your source code explaining how to
compile the program for new Rust developers.

Add some spaces and line breaks to the code so that it is formatted
in an ugly manner. From the Terminal, style the code with the
`cargo fmt` command.

Replace the `println!` macro with `print!`. What happens?
*/

fn main() {
    /* HOW TO COMPILE THIS CODE

    To compile this code, you must have Rust installed. So make sure to install
    rustc (compiler). After having it installed, run in your terminal "rustc src/main.rs"
    to compile the code. It will generate a binary executable that you can run — also in the terminal —
    by calling it like this "./about_me.exe". Or without the ".exe" if your're not in windows.
     */

    let sentences_about_me: [String; 3] = [
        String::from("I'm very short, the shortest people among the ones close to me (friends)."),
        String::from("I'm 22 years old, and my birhthday was August 28th."),
        String::from("I have passion to learn about Rust."),
    ];
    for (i, sentence) in sentences_about_me.iter().enumerate() {
        if i == 0 {
            print!("{}", sentence);
            continue;
        }
        println!("{}", sentence)
    }
}
