use crate::array::Array;

fn parse_block(s: &str) -> (i64, i64) {
    let mut parts = s.split_whitespace();
    let w: i64 = parts.next().unwrap_or("0").parse().unwrap_or(0);
    let h: i64 = parts.next().unwrap_or("0").parse().unwrap_or(0);
    (w, h)
}

fn quick_sort(arr: &mut Array, left: isize, right: isize) {
    if left >= right {
        return;
    }

    let mut i = left;
    let mut j = right;

    let (pivot_w, _pivot_h) = parse_block(&arr.get(((left + right) / 2) as usize));

    while i <= j {
        let (mut w_i, _h_i) = parse_block(&arr.get(i as usize));
        while w_i < pivot_w {
            i += 1;
            let parsed = parse_block(&arr.get(i as usize));
            w_i = parsed.0;
        }

        let (mut w_j, _h_j) = parse_block(&arr.get(j as usize));
        while w_j > pivot_w {
            j -= 1;
            let parsed = parse_block(&arr.get(j as usize));
            w_j = parsed.0;
        }

        if i <= j {
            let temp = arr.get(i as usize);
            arr.replace(i as usize, arr.get(j as usize));
            arr.replace(j as usize, temp);
            i += 1;
            j -= 1;
        }
    }

    if left < j {
        quick_sort(arr, left, j);
    }
    if i < right {
        quick_sort(arr, i, right);
    }
}

pub fn calc_max_pyr_h(blocks: &mut Array) -> i64 {
    if blocks.length() == 0 {
        return 0;
    }

    if blocks.length() > 1 {
        let last = (blocks.length() - 1) as isize;
        quick_sort(blocks, 0, last);
    }

    let mut total_height: i64 = 0;
    let mut current_w: i64 = -1;
    let mut max_h_for_w: i64 = 0;

    for i in 0..blocks.length() {
        let (w, h) = parse_block(&blocks.get(i));

        if w == current_w {
            if h > max_h_for_w {
                max_h_for_w = h;
            }
        } else {
            total_height += max_h_for_w;
            current_w = w;
            max_h_for_w = h;
        }
    }
    total_height += max_h_for_w;

    total_height
}