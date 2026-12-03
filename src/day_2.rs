use std::fs;

const PROGRAM_DATA: &str = "vgovogorroggbbgoobovbrgbvggrbvoggbvorbvbvovvovorogbrvrvrogggogoggvggrgrrbgogbborbbgbbrbrorgvgrvgbggrrbrrvvggovogvgrborbobrbogovroogvggrgrorbrovrogroggbvgggbgoorrrbrvogvbvvoooogrvvvbbvggoroggrvbogrrvorvbrbovbgvborogrgrbgbggrrrrvvrrbgorgborbvgrvrrogrggrrggrbbbbvovrorrrrvbvorgrvogbvgoorbvggggrogobvbgvgvoogrgvoggbbvogogbrgggvbvovvvbvrogorvbrbrrrrvovggrrvogoggrovvgggggbrbbbvbvgbogobbvrgvobvbgvbbvvgorvgrgogoobgvrvbvggorrrogrrbgbvgooggggoogogbgrrvoorrvgvbrgorgggbgvgovrrvrbgvgrrrvgogrvrgobggvbrgbgrvoggggovogorovvvorrgrorvorbvvrrgbbrgbrggbvggbbrorggboggvrobvbrgoorgvgrrbrovgrgbrgrobbgvvgbbooogovogvgovrbrogvrrvoborggvrvrvvrrgvvggvgbvogggrvgoogvrgrvrroggbrgvgbgorbgorrgbbvgbbbgovrvvgorrbvgvbvovvoovvgvgggbooovrvrrrgogbbogbgogrbrbbgrvbbrbvbgvrbgobgrobgggggorgggrrgoggrgrgvrrbgbobggbvrbrbggrogrborvvvbrbbrogrrggrovgrgvovgvorrrogobgogrvogvrgrgvovrgvgrrrrgobgvrvrbbgrgoorgrgbggrrobbgborbogbbvrvobgbbggbggogorrgoovoggobgggvvovbrogggvbgogobobgvbgbgogrvvbrgvrgrgbovbogrobogbogoogorbrgbrrbrrgroogggrbbggrbbggvborgroogrvrgvovvvooobbggrogvobogvgobooogoooggrogooggvvborogrgbbooorgvgovb";

pub fn part_1(input_path: Option<&str>) -> u32 {
    let program = input_path.unwrap_or_else(|| PROGRAM_DATA);

    let mut waypoints = "roygbv".chars().cycle().peekable();
    let mut distance: u32 = 0;

    for program_input in program.chars() {
        // dbg!(waypoints.peek(), program_input);
        if program_input == *waypoints.peek().unwrap() {
            distance += 6;
        }
        while program_input != *waypoints.peek().unwrap() {
            distance += 1;
            waypoints.next();
            // dbg!(distance);
        }
    }

    distance
}

// pub fn part_2(input_path: Option<&str>) -> u32 {
//     let program = fs::read_to_string(input_path.unwrap_or_else(|| EXERCISE_INPUT_DATA)).unwrap();
//
//     "roygbv"
//     "rvbgyo"
//     let mut waypoints = "roygbv".chars().cycle().peekable();
//     let mut distance: u32 = 0;
//
//     for program_input in program.chars() {
//         // dbg!(waypoints.peek(), program_input);
//         if (program_input == *waypoints.peek().unwrap()) {
//             distance += 6;
//         }
//         while (program_input != *waypoints.peek().unwrap()) {
//             distance += 1;
//             waypoints.next();
//             // dbg!(distance);
//         }
//     }
//
//     distance
// }

// fn order_input() -> Chars<> {
//
// }


#[cfg(test)]
mod tests {
    const SMALL_TEST_INPUT_DATA_1: &str = "obbvb";
    const SMALL_TEST_INPUT_DATA_2: &str = "roygbv";
    const SMALL_TEST_INPUT_DATA_3: &str = "vbgyor";
    const SMALL_TEST_INPUT_DATA_4: &str = "vvvvvv";
    const SMALL_TEST_INPUT_DATA_5: &str = "tests/data/day_2/day2_smallInput5.txt";
    const SMALL_TEST_INPUT_DATA_6: &str = "tests/data/day_2/day2_smallInput6.txt";
    const SMALL_TEST_INPUT_DATA_7: &str = "tests/data/day_2/day2_smallInput7.txt";
    const SMALL_TEST_INPUT_DATA_8: &str = "tests/data/day_2/day2_smallInput8.txt";

    #[test]
    fn part_1_1() {
        assert_eq!(super::part_1(Some(SMALL_TEST_INPUT_DATA_1)), 16);
    }
    #[test]
    fn part_1_2() {
        assert_eq!(super::part_1(Some(SMALL_TEST_INPUT_DATA_2)), 11);
    }
    #[test]
    fn part_1_3() {
        assert_eq!(super::part_1(Some(SMALL_TEST_INPUT_DATA_3)), 30);
    }
    #[test]
    fn part_1_4() {
        assert_eq!(super::part_1(Some(SMALL_TEST_INPUT_DATA_4)), 35);
    }

    #[test]
    fn part_1_big_input() {
        assert_eq!(super::part_1(None), 3856);
    }

    // #[test]
    // fn part_2_1() {
    //     assert_eq!(super::part_2(Some(SMALL_TEST_INPUT_DATA_5)), 32);
    // }
    //
    // #[test]
    // fn part_2_2() {
    //     assert_eq!(super::part_2(Some(SMALL_TEST_INPUT_DATA_6)), 33);
    // }
    //
    // #[test]
    // fn part_2_3() {
    //     assert_eq!(super::part_2(Some(SMALL_TEST_INPUT_DATA_7)), 55);
    // }
    //
    // #[test]
    // fn part_2_4() {
    //     assert_eq!(super::part_2(Some(SMALL_TEST_INPUT_DATA_8)), 103);
    // }
    // #[test]
    // fn part_2_big_input() {
    //     assert_eq!(super::part_2(None), 117046800);
    // }
}
