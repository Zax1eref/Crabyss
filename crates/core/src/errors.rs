//! Plain-language notes for the compiler errors beginners meet most.

/// `(code, English, Thai)`
const NOTES: &[(&str, &str, &str)] = &[
    ("E0004", "Your `match` misses at least one possible value. Add an arm for it, or a catch-all `_` arm.", "`match` ยังไม่ครบทุกค่าที่เป็นไปได้ เพิ่มแขนสำหรับค่าที่ขาด หรือใช้ `_` รับค่าที่เหลือ"),
    ("E0023", "This pattern has the wrong number of fields for the variant.", "จำนวนช่องใน pattern ไม่ตรงกับที่ variant นั้นมี"),
    ("E0027", "The pattern leaves out some fields. Name them all, or end with `..`.", "pattern ยังไม่ครบทุก field ใส่ให้ครบ หรือปิดท้ายด้วย `..`"),
    ("E0040", "You cannot call `.drop()` yourself. Use `drop(value)`.", "เรียก `.drop()` เองไม่ได้ ให้ใช้ `drop(value)`"),
    ("E0046", "The trait asks for a method that your `impl` does not have yet.", "trait กำหนด method ที่ใน `impl` ของคุณยังไม่มี"),
    ("E0061", "The call has a different number of arguments than the function takes.", "จำนวน argument ที่ส่ง ไม่ตรงกับที่ฟังก์ชันรับ"),
    ("E0063", "A struct value must set every field. One is missing.", "การสร้าง struct ต้องใส่ค่าให้ครบทุก field ตอนนี้ยังขาดอยู่"),
    ("E0072", "A type that contains itself would have infinite size. Put a `Box` around the inner one.", "type ที่มีตัวเองอยู่ข้างในจะมีขนาดไม่สิ้นสุด ให้ห่อตัวข้างในด้วย `Box`"),
    ("E0106", "A reference in this type needs a lifetime, because Rust cannot tell what it borrows from.", "reference ใน type นี้ต้องระบุ lifetime เพราะ Rust ไม่รู้ว่ายืมมาจากไหน"),
    ("E0133", "This needs an `unsafe` block.", "ส่วนนี้ต้องอยู่ในบล็อก `unsafe`"),
    ("E0255", "This name is already used here. Rename one of them.", "ชื่อนี้ถูกใช้ไปแล้วในที่เดียวกัน เปลี่ยนชื่ออันใดอันหนึ่ง"),
    ("E0261", "This lifetime is used but never declared. Add it in `<'a>` after the name.", "ใช้ lifetime นี้โดยยังไม่ได้ประกาศ ให้เพิ่ม `<'a>` หลังชื่อ"),
    ("E0267", "`break` and `continue` only work inside a loop.", "`break` และ `continue` ใช้ได้ในลูปเท่านั้น"),
    ("E0277", "This type cannot do what you ask of it here: a trait is missing. Read the line after `error` to see which one.", "type นี้ทำสิ่งที่สั่งไม่ได้เพราะขาด trait บางตัว ดูบรรทัดหลังคำว่า `error` ว่าขาดตัวไหน"),
    ("E0282", "Rust cannot work out the type. Write it down, for example `let x: i32 = …`.", "Rust เดา type ไม่ออก ให้เขียนระบุ เช่น `let x: i32 = …`"),
    ("E0283", "More than one type would fit here. Say which one you want.", "ตรงนี้เป็นได้หลาย type ให้ระบุว่าต้องการ type ไหน"),
    ("E0308", "The types do not match: Rust expected one type and got another. Also check for a missing return value or a `;` too many on the last line.", "type ไม่ตรงกัน Rust ต้องการแบบหนึ่งแต่ได้อีกแบบ ลองเช็กด้วยว่าลืมคืนค่า หรือมี `;` เกินที่บรรทัดสุดท้ายหรือไม่"),
    ("E0369", "This operator does not work on this type.", "ใช้เครื่องหมายนี้กับ type นี้ไม่ได้"),
    ("E0373", "The closure may outlive the values it borrows. Write `move` before `||` so it takes them along.", "closure อาจอยู่นานกว่าค่าที่ยืมมา ใส่ `move` หน้า `||` เพื่อให้มันรับค่าไปเลย"),
    ("E0381", "The variable has no value yet when you use it.", "ใช้ตัวแปรทั้งที่ยังไม่ได้ใส่ค่า"),
    ("E0382", "This value was moved to a new owner, so the old name can no longer be used. Borrow it with `&`, or clone it if you really need two.", "ค่านี้ถูกย้าย (move) ไปให้เจ้าของใหม่แล้ว ชื่อเดิมจึงใช้ไม่ได้ ให้ยืมด้วย `&` หรือ clone ถ้าต้องการสองชุดจริง ๆ"),
    ("E0384", "The variable is immutable. Add `mut` after `let` if it should change.", "ตัวแปรนี้แก้ค่าไม่ได้ ถ้าต้องการให้เปลี่ยนได้ ใส่ `mut` หลัง `let`"),
    ("E0403", "The same generic name is declared twice.", "ประกาศชื่อ generic ซ้ำกัน"),
    ("E0404", "Only a trait can stand here, and this is not one.", "ตำแหน่งนี้ต้องเป็น trait แต่ชื่อนี้ไม่ใช่"),
    ("E0405", "Rust does not know this trait. Check the spelling, or bring it in with `use`.", "Rust ไม่รู้จัก trait นี้ เช็กตัวสะกด หรือนำเข้าด้วย `use`"),
    ("E0407", "This method is not part of the trait.", "method นี้ไม่ได้อยู่ใน trait"),
    ("E0412", "Rust does not know this type. Check the spelling, or bring it in with `use`.", "Rust ไม่รู้จัก type นี้ เช็กตัวสะกด หรือนำเข้าด้วย `use`"),
    ("E0423", "This name is not a value you can use like this.", "ชื่อนี้ใช้เป็นค่าแบบนี้ไม่ได้"),
    ("E0424", "The method uses `self` but does not take it. Add `&self` as the first parameter.", "method ใช้ `self` แต่ไม่ได้รับเข้ามา เพิ่ม `&self` เป็น parameter แรก"),
    ("E0425", "Rust cannot find this name. Check the spelling, and that it was created before this line in the same block.", "Rust หาชื่อนี้ไม่เจอ เช็กตัวสะกด และดูว่าสร้างไว้ก่อนบรรทัดนี้ในบล็อกเดียวกันหรือยัง"),
    ("E0428", "The same name is defined twice. In stages without a `main`, the game adds its own, so do not write one.", "มีชื่อเดียวกันสองที่ ด่านที่ไม่มี `main` ให้ เกมจะเติมให้เอง ไม่ต้องเขียนเพิ่ม"),
    ("E0432", "This `use` path leads nowhere. Check each part of it.", "path หลัง `use` ไม่มีอยู่จริง เช็กทีละส่วน"),
    ("E0433", "Part of this path is unknown. Check the spelling, or add a `use` line.", "ไม่รู้จักบางส่วนของ path เช็กตัวสะกด หรือเพิ่มบรรทัด `use`"),
    ("E0434", "A `fn` cannot see variables outside it. Pass them in, or use a closure.", "`fn` มองไม่เห็นตัวแปรข้างนอก ให้ส่งเข้าไป หรือใช้ closure"),
    ("E0451", "This field is private. Mark it `pub`, or go through a function.", "field นี้เป็น private ให้ใส่ `pub` หรือเข้าถึงผ่านฟังก์ชัน"),
    ("E0499", "Two `&mut` borrows of the same value are alive at once. Finish with the first before you make the second.", "มี `&mut` ของค่าเดียวกันสองอันพร้อมกัน ใช้อันแรกให้จบก่อนจึงยืมอันที่สอง"),
    ("E0502", "The value is borrowed with `&` and with `&mut` at the same time. Let one borrow end first.", "ค่านี้ถูกยืมทั้งแบบ `&` และ `&mut` พร้อมกัน ให้ฝั่งหนึ่งจบก่อน"),
    ("E0505", "You move the value while something still borrows it.", "คุณย้ายค่านี้ทั้งที่ยังมีคนยืมอยู่"),
    ("E0506", "You change the value while something still borrows it.", "คุณแก้ค่านี้ทั้งที่ยังมีคนยืมอยู่"),
    ("E0507", "You cannot move a value out of something you only borrowed. Borrow it, or clone it.", "ย้ายค่าออกจากสิ่งที่แค่ยืมมาไม่ได้ ให้ยืมต่อ หรือ clone"),
    ("E0515", "This returns a reference to something that is gone when the function ends. Return the value itself.", "คืน reference ไปยังค่าที่หายไปเมื่อฟังก์ชันจบ ให้คืนตัวค่าเองแทน"),
    ("E0560", "The struct has no field with this name.", "struct นี้ไม่มี field ชื่อนี้"),
    ("E0594", "You are changing something that is not mutable. Look for a missing `mut`.", "กำลังแก้ค่าที่แก้ไม่ได้ ลองหาว่าขาด `mut` ตรงไหน"),
    ("E0596", "You need `&mut` here, but the value is not mutable. Look for a missing `mut`.", "ตรงนี้ต้องการ `&mut` แต่ค่าไม่ได้เป็น mutable ลองหาว่าขาด `mut` ตรงไหน"),
    ("E0597", "The value is dropped while a reference to it is still in use. Make the value live longer.", "ค่าถูกทิ้งไปแล้วแต่ reference ยังใช้อยู่ ต้องให้ค่านั้นอยู่นานกว่า"),
    ("E0599", "This type has no such method, or the trait that brings it is missing.", "type นี้ไม่มี method นี้ หรือยังขาด trait ที่ให้ method นี้"),
    ("E0600", "This operator does not work on this type.", "ใช้เครื่องหมายนี้กับ type นี้ไม่ได้"),
    ("E0603", "This item is private. Put `pub` in front of its definition.", "สิ่งนี้เป็น private ใส่ `pub` หน้าตอนประกาศ"),
    ("E0608", "You cannot use `[ ]` on this type.", "ใช้ `[ ]` กับ type นี้ไม่ได้"),
    ("E0609", "There is no field with this name on this type.", "type นี้ไม่มี field ชื่อนี้"),
    ("E0614", "`*` only works on references and pointers. This is a plain value.", "`*` ใช้กับ reference หรือ pointer เท่านั้น แต่นี่เป็นค่าธรรมดา"),
    ("E0615", "This is a method, so it needs `()` to be called.", "นี่คือ method ต้องมี `()` เพื่อเรียก"),
    ("E0616", "This field is private. Mark it `pub`, or go through a method.", "field นี้เป็น private ให้ใส่ `pub` หรือเข้าถึงผ่าน method"),
    ("E0618", "You put `()` after something that is not a function.", "ใส่ `()` หลังสิ่งที่ไม่ใช่ฟังก์ชัน"),
    ("E0689", "Rust does not know which number type this is. Write it down, for example `2.0_f64`.", "Rust ไม่รู้ว่าเป็นตัวเลข type ไหน ให้ระบุ เช่น `2.0_f64`"),
    ("E0716", "A temporary value is gone at the end of its line. Give it a name with `let` first.", "ค่าชั่วคราวหายไปเมื่อจบบรรทัด ตั้งชื่อให้มันด้วย `let` ก่อน"),
];

/// Notes that have no code, found by words in the message.
const PHRASES: &[(&str, &str, &str)] = &[
    ("lifetime may not live long enough", "The lifetimes in the signature promise less than the code returns. Tie the result to the right input.", "lifetime ที่ประกาศไว้ไม่ตรงกับสิ่งที่โค้ดคืนจริง ให้ผูกค่าที่คืนกับ input ตัวที่ถูกต้อง"),
    ("expected `;`", "A `;` is missing at the end of a line.", "ขาด `;` ที่ท้ายบรรทัด"),
    ("unclosed delimiter", "An opening `{`, `(` or `[` is never closed.", "มี `{` `(` หรือ `[` ที่เปิดแล้วยังไม่ได้ปิด"),
    ("unexpected closing delimiter", "There is a closing bracket too many, or its opening one is missing.", "มีวงเล็บปิดเกินมา หรือขาดวงเล็บเปิดที่คู่กัน"),
    ("mismatched closing delimiter", "A bracket is closed by the wrong kind of bracket.", "วงเล็บเปิดกับปิดเป็นคนละแบบกัน"),
    ("unterminated double quote string", "A text is missing its closing `\"`.", "ข้อความยังไม่ปิดด้วย `\"`"),
    ("cannot find macro", "Rust does not know this macro. Check the spelling before the `!`.", "Rust ไม่รู้จัก macro นี้ เช็กตัวสะกดหน้า `!`"),
    ("argument in format string", "The number of `{}` and the number of values after the text differ.", "จำนวน `{}` กับจำนวนค่าที่ตามหลังข้อความไม่เท่ากัน"),
    ("positional argument", "The number of `{}` and the number of values after the text differ.", "จำนวน `{}` กับจำนวนค่าที่ตามหลังข้อความไม่เท่ากัน"),
    ("this arithmetic operation will overflow", "The result does not fit in this number type.", "ผลลัพธ์ใหญ่เกินกว่าที่ type ตัวเลขนี้เก็บได้"),
    ("literal out of range", "This number does not fit in its type.", "ตัวเลขนี้ใหญ่เกินกว่าที่ type จะเก็บได้"),
    ("this operation will panic", "Rust can already see that this line would crash when it runs.", "Rust เห็นล่วงหน้าแล้วว่าบรรทัดนี้จะพังตอนรัน"),
    ("overflow", "A calculation went past what its number type can hold.", "ผลคำนวณเกินขอบเขตของ type ตัวเลขนั้น"),
    ("index out of bounds", "The index is past the end. The last item is at `len() - 1`.", "ตำแหน่งที่อ่านเกินท้าย รายการสุดท้ายอยู่ที่ `len() - 1`"),
    ("on a `None` value", "`unwrap` or `expect` was called on `None`.", "เรียก `unwrap` หรือ `expect` กับค่าที่เป็น `None`"),
    ("on an `Err` value", "`unwrap` or `expect` was called on an `Err`.", "เรียก `unwrap` หรือ `expect` กับค่าที่เป็น `Err`"),
    ("not yet implemented", "There is still a `todo!()` in your code. Replace it with your own.", "ในโค้ดยังมี `todo!()` อยู่ แทนที่ด้วยโค้ดของคุณ"),
    ("already borrowed", "A `RefCell` was borrowed twice in a way that clashes.", "`RefCell` ถูกยืมซ้อนกันจนขัดกัน"),
    ("already mutably borrowed", "A `RefCell` was borrowed twice in a way that clashes.", "`RefCell` ถูกยืมซ้อนกันจนขัดกัน"),
];

/// Up to three notes that fit these messages, as `(code, English, Thai)`.
pub fn notes(codes: &[String], messages: &[String]) -> Vec<(&'static str, &'static str, &'static str)> {
    let mut found: Vec<_> = NOTES.iter().filter(|(c, ..)| codes.iter().any(|x| x == c)).copied().collect();
    if found.is_empty() {
        found = PHRASES
            .iter()
            .filter(|(p, ..)| messages.iter().any(|m| m.contains(p)))
            .map(|(_, en, th)| ("", *en, *th))
            .take(1)
            .collect();
    }
    found.truncate(3);
    found
}
