# The course format

Each topic is one text file. The number in the file name is only for sorting; the order in the game is the list in `crates/core/src/content.rs`.

A topic starts with a header, then has exactly 15 stages: five easy, five medium, five hard, in that order. Where a line has two languages, they are written `English | ไทย`.

```
key: hello
title: Hello, Rust | สวัสดี Rust
blurb: One line for the map. | หนึ่งบรรทัดสำหรับแผนที่
book: Chapter 1
link: https://doc.rust-lang.org/book/...

#stage First words | คำแรก
@learn
The lesson in English.
@learn.th
บทเรียนภาษาไทย
@task
What to do.
@task.th
สิ่งที่ต้องทำ
@code
fn main() {}
@solution
fn main() { println!("hi"); }
@output
hi
@hint
One nudge.
@hint.th
คำใบ้
```

Text can use `` `code` ``, `**bold**`, lists that start with `- `, and code blocks between lines of three backticks.

## How a stage is won

Use one of these three:

- `@output`: the program must print exactly this. Spaces at the end of a line do not matter.
- `@checks`: Rust statements that run after the player's code. `check!(a, b)` means that `a` must equal `b`. The player writes no `main` here.
- `@unit 2`: the player writes tests, and at least this many must pass.

## Rules

- `@need a ;; b`: the code must contain each of these.
- `@ban a ;; b`: the code must contain none of these.

The game compares Rust tokens, so spacing does not matter, and comments and text in quotes do not count. Start a pattern with `~` to look inside quotes instead, as in `@need ~\n`.

After an edit, run `cargo xtask verify`. It compiles every solution, which has to pass, and every starter, which must not.

## The final program

`goal.txt` holds the 17 parts of the million fish, one for each topic and in the same order. The format is the same, with one more section: `@main` is what the program does when a part with `@output` is tried out.

`goal_main.rs` joins the parts. It must work with every correct answer to a part, so it only uses the names and types that the tasks ask for. `cargo xtask verify goal` checks all parts and then runs the whole program.

## The detailed explanations

`@learn` is the short explanation. The detailed one, which the game shows below it when the player chooses "Detailed", is in `more/`, in a file with the same name as the topic:

```
#more hello-easy-1
The detailed text in English, with code blocks.
@th
ข้อความภาษาไทย

[1]
```

The name after `#more` is the topic key, the level and the number of the stage. The parts of the final program are called `goal-` and the topic key, as in `goal-hello`. In the Thai text, a line with `[1]` stands for the first code block of the English text, `[2]` for the second, and so on. So the code is written only once.

`cargo xtask verify` also tries every code block. What stands after the three opening backticks says what has to happen:

- nothing: it compiles and runs. If there are comments such as `// prints 5`, they must match the whole output, line by line.
- `error E0382`: it does not compile, and the compiler gives this error. `error` alone accepts any error.
- `panic`: it compiles and then stops with a panic.
- `text`: it is not code and is not tried.

A block without `fn main` is put into one.
