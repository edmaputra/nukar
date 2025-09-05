use tui::{
    backend::Backend,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Style},
    text::{Span, Spans},
    widgets::{Block, Borders, Paragraph, Tabs},
    Frame,
};

use super::app::{App, AppState};

pub fn draw<B: Backend>(f: &mut Frame<B>, app: &App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),  // Tabs
            Constraint::Min(0),     // Content
            Constraint::Length(3),  // Status bar
        ])
        .split(f.size());

    draw_tabs(f, app, chunks[0]);
    
    match app.state {
        AppState::Login => draw_login(f, app, chunks[1]),
        AppState::Dashboard => draw_dashboard(f, app, chunks[1]),
        AppState::Products => draw_products(f, app, chunks[1]),
        AppState::Transaction => draw_transaction(f, app, chunks[1]),
        AppState::Reports => draw_reports(f, app, chunks[1]),
    }

    draw_status_bar(f, app, chunks[2]);
}

fn draw_tabs<B: Backend>(f: &mut Frame<B>, app: &App, area: Rect) {
    let titles = app
        .tabs
        .iter()
        .map(|t| Spans::from(Span::styled(*t, Style::default().fg(Color::White))))
        .collect();

    let tabs = Tabs::new(titles)
        .block(Block::default().borders(Borders::ALL).title("Nukar POS"))
        .select(app.selected_tab)
        .style(Style::default().fg(Color::White))
        .highlight_style(Style::default().fg(Color::Yellow));

    f.render_widget(tabs, area);
}

fn draw_login<B: Backend>(f: &mut Frame<B>, app: &App, area: Rect) {
    let block = Block::default()
        .title("Login")
        .borders(Borders::ALL);
    f.render_widget(block, area);
}

fn draw_dashboard<B: Backend>(f: &mut Frame<B>, app: &App, area: Rect) {
    let block = Block::default()
        .title("Dashboard")
        .borders(Borders::ALL);
    f.render_widget(block, area);
}

fn draw_products<B: Backend>(f: &mut Frame<B>, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(30),
            Constraint::Percentage(70),
        ])
        .split(area);

    // Product List
    let product_list = Block::default()
        .title("Products")
        .borders(Borders::ALL);
    f.render_widget(product_list, chunks[0]);

    // Product Details
    let product_details = Block::default()
        .title("Details")
        .borders(Borders::ALL);
    f.render_widget(product_details, chunks[1]);
}

fn draw_transaction<B: Backend>(f: &mut Frame<B>, app: &App, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage(70),
            Constraint::Percentage(30),
        ])
        .split(area);

    // Cart Items
    let cart = Block::default()
        .title("Cart")
        .borders(Borders::ALL);
    f.render_widget(cart, chunks[0]);

    // Transaction Summary
    let summary = Block::default()
        .title("Summary")
        .borders(Borders::ALL);
    f.render_widget(summary, chunks[1]);
}

fn draw_reports<B: Backend>(f: &mut Frame<B>, app: &App, area: Rect) {
    let block = Block::default()
        .title("Reports")
        .borders(Borders::ALL);
    f.render_widget(block, area);
}

fn draw_status_bar<B: Backend>(f: &mut Frame<B>, app: &App, area: Rect) {
    let status = if let Some(error) = &app.error_message {
        Spans::from(Span::styled(
            error,
            Style::default().fg(Color::Red),
        ))
    } else {
        Spans::from(Span::raw("Press 'q' to quit"))
    };

    let status_bar = Paragraph::new(status)
        .block(Block::default().borders(Borders::ALL))
        .style(Style::default());

    f.render_widget(status_bar, area);
}
