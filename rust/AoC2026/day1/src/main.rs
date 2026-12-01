use std::collections::{BTreeMap, HashMap};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // let list = utils::input_numbers();
    let list = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];

    let mut id_count = HashMap::new();
    for id in list {
        id_count.entry(id).and_modify(|c| *c += 1).or_insert(1);
    }
    let mut count_id: BTreeMap<i32, i32> = BTreeMap::new();
    for e in id_count {
        count_id.insert(e.1, e.0);
    }
    let top_three = count_id.iter().rev().take(3).map(|x| *x.1);
    let btm_three = count_id.iter().take(3).map(|x| *x.1);

    println!(
        "top_three: {}, btm_three: {}",
        top_three.product::<i32>(),
        btm_three.product::<i32>()
    );

    Ok(())
}
