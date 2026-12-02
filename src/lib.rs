




pub fn solve(program: &str) -> usize {

    let waypoints = String::from("roygbv");
    let mut wp_iter = waypoints.chars().cycle();
    let _ = wp_iter.next(); // skip the first waypoint, as we start at it

    program
        .chars()
        .map(|c| count_till(&mut wp_iter, c))
        .sum()

}

pub fn count_till(wps: &mut impl Iterator<Item = char>, target: char) -> usize { 
    let mut count = 0;

    println!("Target is {target}");

    loop {

        count += 1;

        let c = wps.next().unwrap();
        //println!("Current is {c}, count is {count}");

        if c == target {
            break;
        }
    }
    count
}
