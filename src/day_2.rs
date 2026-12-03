

const PROGRAM_DATA: &str = "vgovogorroggbbgoobovbrgbvggrbvoggbvorbvbvovvovorogbrvrvrogggogoggvggrgrrbgogbborbbgbbrbrorgvgrvgbggrrbrrvvggovogvgrborbobrbogovroogvggrgrorbrovrogroggbvgggbgoorrrbrvogvbvvoooogrvvvbbvggoroggrvbogrrvorvbrbovbgvborogrgrbgbggrrrrvvrrbgorgborbvgrvrrogrggrrggrbbbbvovrorrrrvbvorgrvogbvgoorbvggggrogobvbgvgvoogrgvoggbbvogogbrgggvbvovvvbvrogorvbrbrrrrvovggrrvogoggrovvgggggbrbbbvbvgbogobbvrgvobvbgvbbvvgorvgrgogoobgvrvbvggorrrogrrbgbvgooggggoogogbgrrvoorrvgvbrgorgggbgvgovrrvrbgvgrrrvgogrvrgobggvbrgbgrvoggggovogorovvvorrgrorvorbvvrrgbbrgbrggbvggbbrorggboggvrobvbrgoorgvgrrbrovgrgbrgrobbgvvgbbooogovogvgovrbrogvrrvoborggvrvrvvrrgvvggvgbvogggrvgoogvrgrvrroggbrgvgbgorbgorrgbbvgbbbgovrvvgorrbvgvbvovvoovvgvgggbooovrvrrrgogbbogbgogrbrbbgrvbbrbvbgvrbgobgrobgggggorgggrrgoggrgrgvrrbgbobggbvrbrbggrogrborvvvbrbbrogrrggrovgrgvovgvorrrogobgogrvogvrgrgvovrgvgrrrrgobgvrvrbbgrgoorgrgbggrrobbgborbogbbvrvobgbbggbggogorrgoovoggobgggvvovbrogggvbgogobobgvbgbgogrvvbrgvrgrgbovbogrobogbogoogorbrgbrrbrrgroogggrbbggrbbggvborgroogrvrgvovvvooobbggrogvobogvgobooogoooggrogooggvvborogrgbbooorgvgovb";

pub fn part_1(program_data: Option<&str>) -> u32 {
    let program = program_data.unwrap_or_else(|| PROGRAM_DATA);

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

pub fn part_2(program_data: Option<&str>) -> u32 {
    let program = program_data.unwrap_or_else(|| PROGRAM_DATA);
    part_1(Some(&order_input(program)))
}
fn order_input(program: &str) -> String {
    let rev_waypoints = "rvbgyo";

    let mut program_as_vec: Vec<char> = program.chars().collect();
    program_as_vec.sort_by_key(|&c| rev_waypoints.find(c).unwrap_or(usize::MAX));
    program_as_vec.into_iter().collect()
}


#[cfg(test)]
mod tests {
    use rstest::rstest;

    const SMALL_TEST_INPUT_DATA_1: &str = "obbvb";
    const SMALL_TEST_INPUT_DATA_2: &str = "roygbv";
    const SMALL_TEST_INPUT_DATA_3: &str = "vbgyor";
    const SMALL_TEST_INPUT_DATA_4: &str = "vvvvvv";
    const SMALL_TEST_INPUT_DATA_5: &str = "rrbbyy";
    const SMALL_TEST_INPUT_DATA_6: &str = "vrvbvg";
    const SMALL_TEST_INPUT_DATA_7: &str = "groovyyoyo";
    const SMALL_TEST_INPUT_DATA_8: &str = "roygbvroygbvroygbv";


    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_1), 16)]
    #[case(Some(SMALL_TEST_INPUT_DATA_2), 11)]
    #[case(Some(SMALL_TEST_INPUT_DATA_3), 30)]
    #[case(Some(SMALL_TEST_INPUT_DATA_4), 35)]
    #[case(None, 3856)]
    fn part_1_cases(#[case] input: Option<&str>, #[case] expected: u32) {
        assert_eq!(super::part_1(input), expected);
    }

    #[rstest]
    #[case(Some(SMALL_TEST_INPUT_DATA_5), 32)]
    #[case(Some(SMALL_TEST_INPUT_DATA_6), 33)]
    #[case(Some(SMALL_TEST_INPUT_DATA_7), 55)]
    #[case(Some(SMALL_TEST_INPUT_DATA_8), 103)]
    #[case(None, 6415)]
    fn part_2_cases(#[case] input: Option<&str>, #[case] expected: u32) {
        assert_eq!(super::part_2(input), expected);
    }

}
