pub fn to_pascal_case(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut capitalize = true;

    for ch in text.chars() {
        if matches!(ch, '_' | '-' | ' ') {
            capitalize = true;
        } else if capitalize {
            out.extend(ch.to_uppercase());
            capitalize = false;
        } else {
            out.push(ch);
        }
    }

    out
}
