pub struct Statistics {

    pub games_played: usize,
    pub total_food_eaten: usize,
    pub total_deaths: usize,
    pub longest_snake: usize,
}

impl Statistics {
    pub fn new() -> Self {
        Self {
            games_played: 0,

            total_food_eaten: 0,

            total_deaths: 0,

            longest_snake: 0,
        }
    }


    pub fn add_food(
        &mut self,
    ) {
        self.total_food_eaten += 1;
    }


    pub fn add_death(
        &mut self,
    ) {
        self.total_deaths += 1;
    }


    pub fn add_game(
        &mut self,
    ) {
        self.games_played += 1;
    }


    pub fn update_longest(
        &mut self,
        snake_length: usize,
    ) {
        if snake_length >
            self.longest_snake
        {
            self.longest_snake =
                snake_length;
        }
    }
}
