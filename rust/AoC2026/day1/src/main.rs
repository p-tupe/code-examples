use std::collections::{BTreeMap, HashMap};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let list = utils::input_numbers();
    // let list: Vec<u64> = vec![
    //     57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    // ];

    let mut id_count = HashMap::new();
    for id in list {
        *id_count.entry(id).or_insert(1) += 1;
    }
    let count_id: BTreeMap<u64, u64> = id_count.iter().map(|(&id, &c)| (c, id)).collect();
    let top_three: u64 = count_id.iter().rev().take(3).map(|x| *x.1).product();
    let btm_three: u64 = count_id.iter().take(3).map(|x| *x.1).product();
    println!("top_three: {}, btm_three: {}", top_three, btm_three);

    Ok(())
}
