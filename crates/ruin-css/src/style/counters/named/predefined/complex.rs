//! CSS Counter Styles Level 3 §7.1.3 and §7.2, bounded by signed 32-bit counter values.
pub(in crate::style::counters::named) fn chinese(n: i64, traditional: bool, formal: bool) -> Option<String> {
    // Changing range on an extending rule cannot extend the algorithm's supported domain.
    if !(0..=9999).contains(&n) {
        return None;
    }
    let digits: [char; 10] = match (formal, traditional) {
        (false, _) => ['零', '一', '二', '三', '四', '五', '六', '七', '八', '九'],
        (true, false) => ['零', '壹', '贰', '叁', '肆', '伍', '陆', '柒', '捌', '玖'],
        (true, true) => ['零', '壹', '貳', '參', '肆', '伍', '陸', '柒', '捌', '玖'],
    };
    if n == 0 {
        return Some(digits[0].to_string());
    }
    let units = if formal {
        ['仟', '佰', '拾', ' ']
    } else {
        ['千', '百', '十', ' ']
    };
    let mut out = String::new();
    let mut zero = false;
    for (i, divisor) in [1000, 100, 10, 1].into_iter().enumerate() {
        let digit = (n / divisor % 10) as usize;
        if digit == 0 {
            zero |= !out.is_empty();
        } else {
            if zero {
                out.push(digits[0]);
                zero = false;
            }
            if formal || !(i == 2 && n < 20) {
                out.push(digits[digit]);
            }
            if i != 3 {
                out.push(units[i]);
            }
        }
    }
    Some(out)
}
pub(in crate::style::counters::named) fn ethiopic(n: i64) -> Option<String> {
    if n < 1 {
        return None;
    }
    if n == 1 {
        return Some("፩".into());
    }
    let mut groups = [0; 5];
    let mut length = 0;
    let mut remaining = n;
    while remaining != 0 {
        groups[length] = remaining % 100;
        remaining /= 100;
        length += 1;
    }
    let mut out = String::new();
    for i in (0..length).rev() {
        let value = groups[i];
        if value != 0 && !(value == 1 && (i == length - 1 || i % 2 == 1)) {
            if value >= 10 {
                out.push(char::from_u32(0x1371 + (value / 10) as u32).unwrap());
            }
            if value % 10 != 0 {
                out.push(char::from_u32(0x1368 + (value % 10) as u32).unwrap());
            }
        }
        if i % 2 == 1 && value != 0 {
            out.push('፻');
        }
        if i % 2 == 0 && i != 0 {
            out.push('፼');
        }
    }
    Some(out)
}
