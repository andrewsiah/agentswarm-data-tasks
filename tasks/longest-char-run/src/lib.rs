pub fn longest_char_run(input: &str) -> usize {
    let mut chars = input.chars();
    let Some(first) = chars.next() else {
        return 0;
    };

    let mut max_run = 1usize;
    let mut current_run = 1usize;
    let mut prev = first;

    for c in chars {
        if c == prev {
            current_run += 1;
            if current_run > max_run {
                max_run = current_run;
            }
        } else {
            current_run = 1;
        }
        prev = c;
    }

    max_run
}
