use crate::hashSet::HashSet;
use std::io::{self, Read, Write};
use std::iter;

pub struct Subset {
    pub elements: Box<[String]>,
}

struct TokenReader {
    input: String,
    pos: usize,
}

impl TokenReader {
    fn new() -> Self {
        let mut input = String::new();
        let _ = io::stdin().read_to_string(&mut input);
        Self { input, pos: 0 }
    }

    fn next_str(&mut self) -> Option<&str> {
        let rest = self.input.get(self.pos..)?;
        let trimmed = rest.trim_start();
        let skipped = rest.len() - trimmed.len();
        self.pos += skipped;

        if trimmed.is_empty() {
            return None;
        }

        let end = trimmed
            .find(char::is_whitespace)
            .unwrap_or(trimmed.len());
        let token = &trimmed[..end];
        self.pos += end;
        Some(token)
    }

    fn next_usize(&mut self) -> Option<usize> {
        self.next_str()?.parse().ok()
    }

    fn next_string(&mut self) -> Option<String> {
        self.next_str().map(|s| s.to_string())
    }
}

pub fn read_subsets() -> Box<[Subset]> {
    print!("кол-во подмножеств ");
    let _ = io::stdout().flush();

    let mut reader = TokenReader::new();
    let num_sets = match reader.next_usize() {
        Some(n) if n > 0 => n,
        _ => return Box::new([]),
    };

    let mut sets = iter::repeat_with(|| Subset {
        elements: Box::new([]),
    })
    .take(num_sets)
    .collect::<Box<[Subset]>>();

    for i in 0..num_sets {
        print!("кол-во элементов в подмножестве {}: ", i + 1);
        let _ = io::stdout().flush();

        let size = reader.next_usize().unwrap_or(0);
        let mut elements = iter::repeat_with(String::new)
            .take(size)
            .collect::<Box<[String]>>();

        if size > 0 {
            print!("элементы: ");
            let _ = io::stdout().flush();
            let mut actual_count = 0;
            for _ in 0..size {
                if let Some(el) = reader.next_string() {
                    elements[actual_count] = el;
                    actual_count += 1;
                }
            }
            if actual_count < size {
                elements = elements.into_iter().take(actual_count).collect();
            }
        }
        sets[i] = Subset { elements };
    }

    sets
}

pub fn find_inter(set_a: &Subset, set_b: &Subset, common_elements: &mut [String]) -> usize {
    let mut hash_set = HashSet::new(1009);
    for el in set_a.elements.iter() {
        hash_set.add(el);
    }

    let mut added_elements = HashSet::new(1009);
    let mut count = 0;
    for el in set_b.elements.iter() {
        if hash_set.contains(el) && !added_elements.contains(el) {
            added_elements.add(el);
            common_elements[count] = el.clone();
            count += 1;
        }
    }
    count
}

pub fn print_set(s: &Subset) {
    print!("{{");
    for (i, el) in s.elements.iter().enumerate() {
        print!("{}{}", el, if i + 1 < s.elements.len() { ", " } else { "" });
    }
    print!("}}");
}

pub fn find_max_pair(sets: &[Subset]) {
    if sets.len() < 2 {
        println!("нужно минимум 2 подмножества");
        return;
    }

    let mut max_subset_size = 0;
    for s in sets {
        if s.elements.len() > max_subset_size {
            max_subset_size = s.elements.len();
        }
    }

    let mut curr_common = iter::repeat_with(String::new)
        .take(max_subset_size)
        .collect::<Box<[String]>>();
    let mut best_common = iter::repeat_with(String::new)
        .take(max_subset_size)
        .collect::<Box<[String]>>();

    let mut max_count: isize = -1;
    let mut best_idx1 = 0;
    let mut best_idx2 = 1;

    for i in 0..sets.len() {
        for j in (i + 1)..sets.len() {
            let count = find_inter(&sets[i], &sets[j], &mut curr_common);
            if (count as isize) >= max_count {
                max_count = count as isize;
                best_idx1 = i;
                best_idx2 = j;
                for k in 0..count {
                    best_common[k] = curr_common[k].clone();
                }
            }
        }
    }

    print!("\nВывод: {{");
    print_set(&sets[best_idx1]);
    print!(", ");
    print_set(&sets[best_idx2]);
    print!("}}, количество общих элементов: {}", max_count);

    if max_count > 0 {
        let count_usize = max_count as usize;
        print!(" (элемент{}", if count_usize > 1 { "ы " } else { " " });
        for i in 0..count_usize {
            print!("{}", best_common[i]);
            if i + 1 < count_usize {
                print!("{}", if i + 2 == count_usize { " и " } else { ", " });
            }
        }
        print!(")");
    }
    println!();
}