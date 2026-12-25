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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_to_pascal_case() {
        assert_eq!(to_pascal_case("user_profile"), "UserProfile");
        assert_eq!(to_pascal_case("order-item"), "OrderItem");
        assert_eq!(to_pascal_case("todo"), "Todo");
        assert_eq!(to_pascal_case(""), "");
    }
}
