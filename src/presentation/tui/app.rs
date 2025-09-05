pub enum AppState {
    Login,
    Dashboard,
    Products,
    Transaction,
    Reports,
}

pub struct App {
    pub state: AppState,
    pub tabs: Vec<&'static str>,
    pub selected_tab: usize,
    pub should_quit: bool,
    pub error_message: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            state: AppState::Login,
            tabs: vec!["Dashboard", "Products", "Transaction", "Reports"],
            selected_tab: 0,
            should_quit: false,
            error_message: None,
        }
    }
}

impl App {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn next_tab(&mut self) {
        self.selected_tab = (self.selected_tab + 1) % self.tabs.len();
    }

    pub fn previous_tab(&mut self) {
        if self.selected_tab > 0 {
            self.selected_tab -= 1;
        } else {
            self.selected_tab = self.tabs.len() - 1;
        }
    }
}
