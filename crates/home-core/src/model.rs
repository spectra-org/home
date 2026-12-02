//! Home types: `state.home` and the `home` action message.

mod accounts;
mod action;
mod dashboard;
mod state;

pub use accounts::{HomeAccountForm, HomeAccountInfo, HomeCheck, HomeSignIn};
pub use action::HomeAction;
pub use dashboard::{HomeBoardSection, HomeBoardView, HomeCard, HomeDashboard, HomeMedia};
pub use state::{
    HomeArea, HomeBarInfo, HomeEntity, HomeFact, HomeFacts, HomeHouse, HomeInfo, HomeOverviewInfo,
    HomePerson, HomeRoom, HomeWidgetInfo,
};

#[cfg(test)]
mod tests;
