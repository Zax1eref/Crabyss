# Crabyss

A game that teaches you to write Rust, one dive at a time. It is written in Rust itself and runs in the browser, in English and Thai.

17 topics follow the order of *The Rust Programming Language*. Each topic has three levels (easy, medium, hard) with five stages each: 255 stages in all. You write real code, and the real Rust compiler checks it.

## Play

On the web: https://zax1eref.github.io/Crabyss/

On your own computer: double-click `play.bat`, or run this in the folder:

```
cargo run --release
```

The game opens at http://localhost:7878. Your own `rustc` compiles your code, so it also works offline. Progress is kept in the browser.

- **Pearls:** a stage gives 3. A hint costs 1, and looking at the solution leaves 1.
- **Short or Detailed:** every stage has two explanations. The switch above the lesson changes between them, and the game remembers the choice.
- **Review:** a cleared stage comes back after 1, 3, 10 and 30 days, at most five a day, to be written again from memory. "Review" at the bottom of the map opens the next one. Looking at the solution starts that stage again at 1 day.
- **Backup:** Settings can save all progress and code to a file, and load it in another browser.
- **Order:** the easy level of a topic opens the next topic. Settings has "Open all stages" if you want to jump around.

## The goal: a million fish

The course leads to one program that players write themselves, one part for each topic: a sea with a million fish that form shoals and flee from a shark. All cores together move them in less time than a screen shows one picture (16.7 ms at 60 Hz), if the computer is not saving its battery.

A part opens after the easy level of its topic. The goal screen shows the sea live, lists the parts, and launches the finished program: built with full optimisation, measured on one thread and on all of them, with every fish counted at the end. Players can copy the program and run it in their own terminal, where the sea moves live and in colour.

## Put it on the web

`dist/` is the finished web version. It is a plain static folder, so any static host can serve it. It has to be served over http; opening `index.html` as a file does not work.

There is no `rustc` on a static host. There, the game sends the player's code to the public [Rust Playground](https://play.rust-lang.org) and says so on the screen.

After a change to the game, build `dist/` again:

```
rustup target add wasm32-unknown-unknown
cargo xtask build
```

Then run `cargo run --release` again, since the local program carries a copy of `dist/` inside it.

## Change the course

The stages are text files in `content/`. `content/README.md` explains the format. After an edit, let the compiler go through every stage:

```
cargo xtask verify
```

It reports a solution that does not pass and a starter that already does. Add a topic name, such as `cargo xtask verify ownership`, to check only that one.

## Where things are

| Folder | What it holds |
| --- | --- |
| `content/` | The lessons, tasks, checks and solutions |
| `crates/core` | Reads the lessons, builds the checked program, judges the result |
| `crates/web` | The game in the browser (Leptos, compiled to WebAssembly) |
| `crates/swarm` | The living sea on the goal screen |
| `crates/runner` | Compiles and runs code with the local `rustc` |
| `crates/play` | The local program that serves the game |
| `crates/xtask` | `cargo xtask build` and `cargo xtask verify` |
| `web/` | HTML page, styles and icon |

The local program runs the code you type as an ordinary program on your computer, stopped after 5 seconds. It only listens to this computer, so do not put it on a public server; use `dist/` for that.

## Security

- There are no accounts, no passwords, no keys and no database. Progress and code stay in the player's browser.
- That also means that players can change their own progress, for example to open every stage. It affects nobody else, because nothing is shared or ranked. Before adding a leaderboard or accounts, the judging has to move to a server that you control.
- The page has a Content Security Policy: only its own scripts, and connections only to itself and to play.rust-lang.org.
- The local program answers `/api/run` only to its own page (host and header are checked), limits the size of a request, and stops programs that run too long or print too much.
- `cargo xtask build` keeps the folder names of the person who builds the game out of the web version.

---

# ภาษาไทย

เกมสอนเขียน Rust ที่เขียนด้วย Rust เอง เล่นในเบราว์เซอร์ มีภาษาอังกฤษและไทย (กดสลับได้ที่มุมขวาบน)

**เล่น:** บนเว็บที่ https://zax1eref.github.io/Crabyss/ หรือบนเครื่องของคุณ ดับเบิลคลิก `play.bat` หรือรัน `cargo run --release` ในโฟลเดอร์นี้ เกมจะเปิดที่ http://localhost:7878

**เป้าหมาย:** ผู้เล่นเขียนโปรแกรมที่ขยับปลาหนึ่งล้านตัวด้วยตัวเอง หัวข้อละหนึ่งชิ้น ชิ้นส่วนจะเปิดเมื่อผ่านระดับง่ายของหัวข้อนั้น

**คำอธิบายสองแบบ:** ทุกด่านมีแบบย่อและแบบละเอียด กดสลับได้เหนือบทเรียน แบบละเอียดอยู่ใน `content/more/`

**ทบทวน:** ด่านที่ผ่านแล้วจะกลับมาให้เขียนใหม่จากความจำหลัง 1, 3, 10 และ 30 วัน วันละไม่เกิน 5 ด่าน กด "ทบทวน" ที่แถบด้านล่างของแผนที่

**ไฟล์สำรอง:** บันทึกและเปิดไฟล์ความคืบหน้าได้ในตั้งค่า ใช้ย้ายไปเล่นในเครื่องอื่นได้

**เอาขึ้นเว็บ:** อัปโหลดโฟลเดอร์ `dist/` ไปที่โฮสต์แบบ static ที่ไหนก็ได้ บนเว็บเกมจะส่งโค้ดของผู้เล่นไปคอมไพล์ที่ Rust Playground

**แก้ด่าน:** แก้ไฟล์ใน `content/` แล้วรัน `cargo xtask verify` เพื่อตรวจทุกด่าน จากนั้นรัน `cargo xtask build`
