use crate::audio::SoundEffect;
use crate::data::GameData;
use crate::model::{
    CampaignStatus, ContractorTier, Player, Property, PropertyId, ResearchLevel, ResearchReport,
    WalkawayStyle, CAMPAIGN_MAX_WEEKS, WEEKLY_AUCTION_REGISTRATIONS,
};
use crate::screens::Screen;
use crate::sim::auction_sim::{create_auction, update_auction};
use crate::sim::campaign::{
    apply_weekly_pressure, campaign_status, next_unlock_note, suburb_is_unlocked, WeeklyPressure,
};
use crate::sim::maintenance::trigger_due_maintenance;
use crate::sim::renovation::{
    progress_player_renovations, quote_renovation, start_upgrade_project,
};
use crate::sim::rental::{progress_leasing_campaigns, rent_review_due};
use crate::sim::research::{recommended_walkaway, research_cost};
use crate::sim::sale_sim::{simulate_sale, MarketingPlan, ReserveChoice, SaleResult};
use crate::sim::valuation::net_worth;
use crate::ui::*;
use macroquad::prelude::*;
use macroquad_toolkit::audio::SoundManager;
use macroquad_toolkit::settings::{
    GameSettings, SettingsFeatures, SettingsPanel, SettingsPanelAction, SettingsSession,
};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

mod capture;
mod navigation;
mod portfolio_actions;
mod purchase_actions;

enum UiIntent {
    Auction(crate::screens::auction::AuctionUiAction),
    PortfolioSelection(crate::screens::portfolio::PortfolioSelectionAction),
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(crate) struct PurchaseDebrief {
    pub(crate) address: String,
    pub(crate) purchase_price: i64,
    pub(crate) estimated_resale: i64,
    pub(crate) fees: i64,
    pub(crate) cash_to_settle: i64,
    pub(crate) cash_after_settle: i64,
    pub(crate) renovation_allowance: i64,
    pub(crate) walkaway_delta: i64,
    pub(crate) projected_profit: i64,
    #[serde(default)]
    pub(crate) contract_deposit: i64,
    #[serde(default)]
    pub(crate) loan_amount: i64,
    #[serde(default)]
    pub(crate) weekly_rent: i64,
    #[serde(default)]
    pub(crate) weekly_rental_cashflow: i64,
    pub(crate) lesson: String,
}

pub struct App {
    pub(crate) title_background: Texture2D,
    pub(crate) title_settings_open: bool,
    pub(crate) esc_menu_open: bool,
    pub(crate) esc_settings_open: bool,
    pub(crate) fullscreen_enabled: bool,
    pub(crate) settings: GameSettings,
    pub(crate) settings_session: Option<SettingsSession>,
    pub(crate) settings_panel: SettingsPanel,
    pub(crate) audio: SoundManager<SoundEffect>,
    pub(crate) data: GameData,
    pub(crate) player: Player,
    pub(crate) available_properties: Vec<Property>,
    pub(crate) week: u32,
    pub(crate) market_index: usize,
    pub(crate) screen: Screen,
    pub(crate) auction_result_open: bool,
    pub(crate) auction_focus: Option<usize>,
    pub(crate) auction_read: Option<(String, f32)>,
    pub(crate) auction_beat: Option<(String, f32)>,
    pub(crate) current_auction: Option<crate::model::Auction>,
    pub(crate) purchase_debrief: Option<PurchaseDebrief>,
    pub(crate) sale_result: Option<SaleResult>,
    pub(crate) last_weekly_pressure: Option<WeeklyPressure>,
    pub(crate) research_reports: HashMap<PropertyId, ResearchReport>,
    pub(crate) selected_contractor: ContractorTier,
    pub(crate) selected_marketing_plan: MarketingPlan,
    pub(crate) campaign_status: CampaignStatus,
    pub(crate) listing_filter: usize,
    pub(crate) portfolio_index: usize,
    pub(crate) portfolio_page: usize,
    pub(crate) auction_registrations: u8,
    pub(crate) auctioned_property_ids: Vec<PropertyId>,
    pub(crate) walkaway_price: i64,
    pub(crate) walkaway_style: WalkawayStyle,
    pub(crate) property_report_open: bool,
    pub(crate) sale_report_open: bool,
    pub(crate) portfolio_finance_open: bool,
    pub(crate) portfolio_sale_open: bool,
    pub(crate) esc_help_open: bool,
    pub(crate) status: String,
    pub(crate) status_timer: f32,
    pub(crate) status_snapshot: String,
    pending_ui_intent: Option<UiIntent>,
}

impl App {
    pub fn analytics_playing(&self) -> bool {
        self.screen != Screen::Title && !self.esc_menu_open && !self.esc_settings_open
    }

    pub fn new(title_background: Texture2D, mut audio: SoundManager<SoundEffect>) -> Self {
        let data = GameData::load();
        let settings = GameSettings::load(crate::save::GAME_NAME);
        settings.apply_display();
        audio.apply_settings(&settings, true);
        let mut app = Self {
            title_background,
            title_settings_open: false,
            esc_menu_open: false,
            esc_settings_open: false,
            fullscreen_enabled: settings.fullscreen,
            settings,
            settings_session: None,
            settings_panel: SettingsPanel::default(),
            audio,
            data,
            player: Player::new(),
            available_properties: Vec::new(),
            week: 1,
            market_index: 0,
            screen: Screen::Title,
            auction_result_open: false,
            auction_focus: None,
            auction_read: None,
            auction_beat: None,
            current_auction: None,
            purchase_debrief: None,
            sale_result: None,
            last_weekly_pressure: None,
            research_reports: HashMap::new(),
            selected_contractor: ContractorTier::Reliable,
            selected_marketing_plan: MarketingPlan::Standard,
            campaign_status: CampaignStatus::Active,
            listing_filter: 0,
            portfolio_index: 0,
            portfolio_page: 0,
            auction_registrations: WEEKLY_AUCTION_REGISTRATIONS,
            auctioned_property_ids: Vec::new(),
            walkaway_price: 600_000,
            walkaway_style: WalkawayStyle::Balanced,
            property_report_open: false,
            sale_report_open: false,
            portfolio_finance_open: false,
            portfolio_sale_open: false,
            esc_help_open: false,
            status: "Read the market, pick a property, and keep your margin alive.".to_string(),
            status_timer: 0.0,
            status_snapshot: "Read the market, pick a property, and keep your margin alive."
                .to_string(),
            pending_ui_intent: None,
        };
        app.refresh_available_properties();
        app
    }

    pub fn update(&mut self, dt: f32) {
        self.normalize_portfolio_selection();
        if let Some(intent) = self.pending_ui_intent.take() {
            self.apply_ui_intent(intent);
        }
        if self.status != self.status_snapshot {
            self.status_snapshot = self.status.clone();
            self.status_timer = 5.0;
        } else {
            self.status_timer = (self.status_timer - dt).max(0.0);
        }
        if self.screen != Screen::Title && is_key_pressed(KeyCode::Escape) {
            if self.esc_settings_open {
                self.esc_settings_open = false;
                self.settings_session = None;
            } else {
                self.esc_menu_open = !self.esc_menu_open;
            }
        }

        if !self.esc_menu_open && self.screen == Screen::Auction {
            let previous_status = self
                .current_auction
                .as_ref()
                .and_then(|auction| auction.status.clone());
            if let Some(auction) = self.current_auction.as_mut() {
                if let Some((_, remaining)) = self.auction_read.as_mut() {
                    *remaining = (*remaining - dt).max(0.0);
                }
                let before = auction.bidders.clone();
                let previous_bid = auction.current_bid;
                if let Some((_, remaining)) = self.auction_beat.as_mut() {
                    *remaining = (*remaining - dt).max(0.0);
                }
                update_auction(auction, dt);
                if previous_bid != auction.current_bid {
                    self.auction_read = None;
                }
                if let Some(event) =
                    crate::ui::auction_reactions::behavioral_event(&before, auction)
                {
                    self.auction_beat = Some((event, 3.0));
                }
            }
            let completed_status = self
                .current_auction
                .as_ref()
                .and_then(|auction| auction.status.clone());
            if previous_status.is_none() {
                match completed_status {
                    Some(crate::model::AuctionStatus::PassedIn) => {
                        self.status =
                            "Auction passed in. Test the vendor, meet the counteroffer, or leave."
                                .to_string();
                    }
                    Some(crate::model::AuctionStatus::SoldToPlayer) => {
                        self.status =
                            "Hammer down. Review the deposit, loan, rent, and cashflow before settling."
                                .to_string();
                    }
                    Some(crate::model::AuctionStatus::SoldToNpc(_)) => {
                        self.status =
                            "The room has decided. Review the result, then return to listings."
                                .to_string();
                    }
                    None => {}
                }
            }
        }
    }

    pub fn draw(&mut self) {
        clear_background(BACKGROUND);
        begin_ui_frame();

        if self.screen == Screen::Title {
            self.draw_title_screen();
            return;
        }

        set_ui_input_enabled(!self.esc_menu_open);
        self.draw_header();

        match self.screen.clone() {
            Screen::Title => self.draw_title_screen(),
            Screen::Briefing => self.draw_briefing(),
            Screen::Dashboard => self.draw_dashboard(),
            Screen::PropertyList => self.draw_property_list(),
            Screen::PropertyDetail(index) => self.draw_property_detail(index),
            Screen::Auction => {
                self.pending_ui_intent = self.draw_auction().map(UiIntent::Auction);
            }
            Screen::Portfolio => {
                self.pending_ui_intent = self.draw_portfolio().map(UiIntent::PortfolioSelection);
            }
            Screen::SaleResult => self.draw_sale_result(),
        }

        if self.screen != Screen::Auction {
            self.draw_status_bar();
        }
        set_ui_input_enabled(true);

        if self.esc_menu_open {
            self.draw_esc_menu();
        }
    }

    fn apply_ui_intent(&mut self, intent: UiIntent) {
        match intent {
            UiIntent::Auction(action) => self.apply_auction_action(action),
            UiIntent::PortfolioSelection(action) => self.apply_portfolio_selection(action),
        }
    }

    pub(crate) fn market(&self) -> &crate::model::MarketEvent {
        &self.data.market_events[self.market_index]
    }

    pub(crate) fn refresh_campaign_outcome(&mut self) -> bool {
        if self.campaign_status.is_finished() {
            return self.campaign_status == CampaignStatus::Won;
        }
        let outcome = campaign_status(&self.player, self.market(), self.week);
        self.campaign_status = outcome;
        if outcome == CampaignStatus::Won {
            self.player
                .career
                .record_unused_registrations(self.auction_registrations);
            self.auction_registrations = 0;
            self.status = format!(
                "Portfolio established in week {} with {} net worth. Tap RECOVER for the final ledger.",
                self.week,
                format_money(net_worth(&self.player, self.market()))
            );
            true
        } else {
            false
        }
    }

    pub(crate) fn research_level(&self, property_id: PropertyId) -> ResearchLevel {
        self.research_reports
            .get(&property_id)
            .map(|report| report.level)
            .unwrap_or(ResearchLevel::StreetScan)
    }

    pub(crate) fn open_property_detail(&mut self, index: usize) {
        if let Some(property) = self.available_properties.get(index) {
            self.walkaway_price = recommended_walkaway(
                property,
                self.market(),
                self.research_level(property.id),
                self.walkaway_style,
                self.player.reputation,
            );
            self.property_report_open = false;
            self.screen = Screen::PropertyDetail(index);
        }
    }

    pub(crate) fn start_new_game(&mut self) {
        self.player = Player::new();
        self.available_properties.clear();
        self.week = 1;
        self.market_index = 0;
        self.screen = Screen::Briefing;
        self.current_auction = None;
        self.purchase_debrief = None;
        self.sale_result = None;
        self.last_weekly_pressure = None;
        self.research_reports.clear();
        self.selected_contractor = ContractorTier::Reliable;
        self.selected_marketing_plan = MarketingPlan::Standard;
        self.campaign_status = CampaignStatus::Active;
        self.listing_filter = 0;
        self.portfolio_index = 0;
        self.portfolio_page = 0;
        self.auction_registrations = WEEKLY_AUCTION_REGISTRATIONS;
        self.auctioned_property_ids.clear();
        self.walkaway_price = 600_000;
        self.walkaway_style = WalkawayStyle::Balanced;
        self.property_report_open = false;
        self.sale_report_open = false;
        self.portfolio_finance_open = false;
        self.portfolio_sale_open = false;
        self.esc_help_open = false;
        self.status = "Read the brief, then tap OPEN WEEK 1 LISTINGS.".to_string();
        self.title_settings_open = false;
        self.esc_menu_open = false;
        self.esc_settings_open = false;
        self.settings_session = None;
        self.refresh_available_properties();
    }

    pub(crate) fn return_to_title(&mut self) {
        self.screen = Screen::Title;
        self.title_settings_open = false;
        self.esc_menu_open = false;
        self.esc_settings_open = false;
        self.settings_session = None;
        self.property_report_open = false;
        self.sale_report_open = false;
        self.portfolio_finance_open = false;
        self.portfolio_sale_open = false;
        self.esc_help_open = false;
    }

    pub(crate) fn open_settings(&mut self) {
        self.settings_session = Some(SettingsSession::new(
            self.settings.clone(),
            GameSettings::default(),
        ));
        self.settings_panel = SettingsPanel::default();
    }

    pub(crate) fn draw_settings_editor(&mut self, rect: Rect) {
        let pointer = ui_pointer();
        let action = if let Some(session) = self.settings_session.as_mut() {
            self.settings_panel.draw(
                rect,
                pointer,
                session,
                SettingsFeatures {
                    audio: true,
                    fullscreen: true,
                    text_scale: true,
                    ..Default::default()
                },
            )
        } else {
            SettingsPanelAction::Cancel
        };

        match action {
            SettingsPanelAction::Apply => self.commit_settings(),
            SettingsPanelAction::Cancel => {
                self.settings_session = None;
                self.title_settings_open = false;
                self.esc_settings_open = false;
            }
            SettingsPanelAction::None => {}
        }
    }

    fn commit_settings(&mut self) {
        let Some(session) = self.settings_session.as_mut() else {
            return;
        };
        match session.commit(crate::save::GAME_NAME) {
            Ok(()) => {
                self.settings = session.draft.clone();
                self.settings.apply_display();
                self.fullscreen_enabled = self.settings.fullscreen;
                self.audio.apply_settings(&self.settings, true);
                self.settings_session = None;
                self.title_settings_open = false;
                self.esc_settings_open = false;
                self.status = "Settings saved.".to_string();
                self.play_sound(SoundEffect::Button);
            }
            Err(error) => {
                self.status = format!("Settings failed to save: {error}");
            }
        }
    }

    pub(crate) fn play_sound(&self, effect: SoundEffect) {
        self.audio.play_sfx(effect, 0.72);
    }

    pub(crate) fn buy_research(&mut self, property_id: PropertyId, level: ResearchLevel) {
        let current = self.research_level(property_id);
        if level <= current {
            return;
        }

        let cost = research_cost(level, self.player.reputation);
        if self.player.cash < cost {
            self.status = format!("Need {} for {}.", format_money(cost), level.label());
            return;
        }

        let Some(property) = self
            .available_properties
            .iter()
            .find(|property| property.id == property_id)
            .cloned()
        else {
            return;
        };

        self.player.cash -= cost;
        self.research_reports
            .insert(property_id, ResearchReport { level });
        self.walkaway_price = recommended_walkaway(
            &property,
            self.market(),
            level,
            self.walkaway_style,
            self.player.reputation,
        );
        self.status = format!(
            "{} complete for {}. Walk-away updated to {}.",
            level.label(),
            property.address,
            format_money(self.walkaway_price)
        );
        self.play_sound(SoundEffect::Button);
    }

    pub(crate) fn start_auction(&mut self, property_id: PropertyId) {
        if self.auction_registrations == 0 {
            self.status =
                "This week's registrations are used. Tap ADVANCE WEEK on RECOVER.".to_string();
            return;
        }
        let Some(property) = self
            .available_properties
            .iter()
            .find(|property| property.id == property_id)
            .cloned()
        else {
            return;
        };
        self.auction_result_open = false;
        self.auction_focus = None;
        self.auction_beat = None;
        self.auction_read = None;
        self.current_auction = Some(create_auction(
            &property,
            self.market(),
            &self.data.bidder_profiles,
            self.walkaway_price,
            self.research_level(property.id),
            self.walkaway_style,
        ));
        self.player.career.auctions_attended += 1;
        self.auction_registrations -= 1;
        self.auctioned_property_ids.push(property.id);
        self.available_properties
            .retain(|listed| listed.id != property.id);
        self.purchase_debrief = None;
        self.screen = Screen::Auction;
        self.status =
            "Registration complete. Review the terms, then tap START AUCTION CALLS.".to_string();
        self.play_sound(SoundEffect::Button);
    }

    pub(crate) fn buy_upgrade(&mut self, property_id: PropertyId, upgrade_id: &str) {
        let Some(index) = self
            .player
            .properties
            .iter()
            .position(|owned| owned.property.id == property_id)
        else {
            return;
        };
        let Some(upgrade) = self
            .data
            .upgrades
            .iter()
            .find(|upgrade| upgrade.id == upgrade_id)
        else {
            return;
        };
        if self.player.properties[index].has_upgrade(upgrade_id)
            || self.player.properties[index].has_active_upgrade(upgrade_id)
        {
            return;
        }
        if self.player.properties[index].active_renovation.is_some() {
            self.status = "Finish the current renovation before starting another.".to_string();
            return;
        }
        if self.player.properties[index].is_leased {
            self.status = "A tenanted home cannot begin renovation work.".to_string();
            return;
        }
        if self.player.properties[index].leasing_weeks_remaining > 0 {
            self.status =
                "The home is advertised for rent. Finish the leasing week before renovating."
                    .to_string();
            return;
        }

        let quote = quote_renovation(
            &self.player.properties[index],
            upgrade,
            self.selected_contractor,
            self.market(),
            self.player.reputation,
        );
        if self.player.cash < quote.total_cost {
            self.status = "Not enough cash to start that renovation.".to_string();
            return;
        }

        self.player.cash -= quote.total_cost;
        let project = start_upgrade_project(&quote, self.week, self.player.reputation);
        self.player.properties[index].active_renovation = Some(project.clone());
        self.status = format!(
            "{} started: {} week job, {} paid. Advance weeks to finish.",
            upgrade.name,
            project.weeks_total,
            format_money(quote.total_cost)
        );
        self.play_sound(SoundEffect::Button);
    }

    pub(crate) fn sell_property(&mut self, property_id: PropertyId, choice: ReserveChoice) {
        let Some(index) = self
            .player
            .properties
            .iter()
            .position(|owned| owned.property.id == property_id)
        else {
            return;
        };
        if self.player.properties[index].active_renovation.is_some() {
            self.status = "Finish the active renovation before selling.".to_string();
            return;
        }
        let owned = self.player.properties[index].clone();
        let marketing_plan = self.selected_marketing_plan;
        let marketing_cost = marketing_plan.cost();
        if self.player.cash < marketing_cost {
            self.status = format!(
                "Need {} for the {} campaign.",
                format_money(marketing_cost),
                marketing_plan.label()
            );
            return;
        }

        self.player.cash -= marketing_cost;
        let result = simulate_sale(&owned, self.market(), choice, marketing_plan);

        if let Some(sale_price) = result.sale_price {
            self.player.cash += sale_price - result.selling_fees - owned.debt;
            self.player.debt -= owned.debt;
            self.player.reputation += result.reputation_delta;
            self.player.properties.remove(index);
            self.player.career.homes_sold += 1;
            self.player.career.realized_profit += result.profit;
            self.portfolio_index = self
                .portfolio_index
                .min(self.player.properties.len().saturating_sub(1));
            self.status = format!(
                "{} sale complete with {} {}. {}",
                choice.label(),
                if result.profit >= 0 { "profit" } else { "loss" },
                format_money(result.profit.abs()),
                result.reputation_reason
            );
        } else {
            let holding = self.player.properties[index].property.holding_cost_per_week;
            self.player.cash -= holding;
            self.player.properties[index].weeks_held += 1;
            self.status = "Auction passed in. One more week of holding costs was paid.".to_string();
        }

        self.sale_result = Some(result);
        self.sale_report_open = false;
        let current_net_worth = net_worth(&self.player, self.market());
        self.campaign_status = campaign_status(&self.player, self.market(), self.week);
        if self.campaign_status == CampaignStatus::Won {
            self.player
                .career
                .record_unused_registrations(self.auction_registrations);
            self.auction_registrations = 0;
            self.status = format!(
                "Campaign won with {} net worth. Review the sale result.",
                format_money(current_net_worth)
            );
        }
        self.screen = Screen::SaleResult;
    }

    pub(crate) fn advance_week(&mut self) {
        if self.campaign_status.is_finished() {
            self.status = format!("{}.", self.campaign_status.label());
            return;
        }
        if let Some(index) = self.player.properties.iter().position(rent_review_due) {
            self.portfolio_index = index;
            self.screen = Screen::Portfolio;
            self.status = format!(
                "Resolve the rent review at {} before advancing the week.",
                self.player.properties[index].property.address
            );
            return;
        }

        let market = self.market().clone();
        self.player
            .career
            .record_unused_registrations(self.auction_registrations);
        self.auction_registrations = 0;
        let pressure = apply_weekly_pressure(&mut self.player, &market);
        self.last_weekly_pressure = Some(pressure.clone());
        let completed_jobs = progress_player_renovations(&mut self.player);
        let completed_leases = progress_leasing_campaigns(&mut self.player);
        let maintenance_notices = trigger_due_maintenance(&mut self.player);
        self.week += 1;
        self.market_index = ((self.week - 1) as usize) % self.data.market_events.len();
        let current_net_worth = net_worth(&self.player, self.market());
        self.campaign_status = campaign_status(&self.player, self.market(), self.week);
        if self.campaign_status == CampaignStatus::Active {
            self.auction_registrations = WEEKLY_AUCTION_REGISTRATIONS;
        }
        self.refresh_available_properties();
        self.status = match self.campaign_status {
            CampaignStatus::Won => format!(
                "Campaign won in week {} with {} net worth.",
                self.week,
                format_money(current_net_worth)
            ),
            CampaignStatus::Failed => format!(
                "Campaign closed after week {}. Final net worth: {}.",
                CAMPAIGN_MAX_WEEKS,
                format_money(current_net_worth)
            ),
            CampaignStatus::Active => {
                let pressure_note = if pressure.total > 0 {
                    format!(
                        "Rent {}. Costs {} ({} property, {} interest, {} management).",
                        format_money(pressure.rental_income),
                        format_money(pressure.total),
                        format_money(pressure.holding_cost),
                        format_money(pressure.debt_interest),
                        format_money(pressure.rental_operating_cost)
                    )
                } else {
                    "No carrying costs this week.".to_string()
                };
                let cashflow_note = if pressure.shortfall_added_to_debt > 0 {
                    format!(
                        " Cash shortfall added {} to debt.",
                        format_money(pressure.shortfall_added_to_debt)
                    )
                } else {
                    String::new()
                };
                let renovation_note = if completed_jobs.is_empty() {
                    String::new()
                } else {
                    format!(" {}", completed_jobs.join(" "))
                };
                let maintenance_note = if maintenance_notices.is_empty() {
                    String::new()
                } else {
                    format!(" Maintenance: {}", maintenance_notices.join(" "))
                };
                let leasing_note = if completed_leases.is_empty() {
                    String::new()
                } else {
                    format!(" Leasing: {}", completed_leases.join(" "))
                };
                format!(
                    "Week {} market pulse. {}{}{}{}{} {}",
                    self.week,
                    pressure_note,
                    cashflow_note,
                    renovation_note,
                    maintenance_note,
                    leasing_note,
                    next_unlock_note(self.week, current_net_worth, self.player.reputation)
                )
            }
        };
        self.play_sound(SoundEffect::Week);
    }

    pub(crate) fn refresh_available_properties(&mut self) {
        let current_net_worth = net_worth(&self.player, self.market());
        let owned_ids: Vec<PropertyId> = self
            .player
            .properties
            .iter()
            .map(|owned| owned.property.id)
            .collect();
        let mut schedule: Vec<Property> = self
            .data
            .properties
            .iter()
            .map(Property::from_template)
            .filter(|property| !owned_ids.contains(&property.id))
            .filter(|property| !self.auctioned_property_ids.contains(&property.id))
            .filter(|property| {
                suburb_is_unlocked(
                    &property.suburb,
                    self.week,
                    current_net_worth,
                    self.player.reputation,
                )
            })
            .collect();
        if !schedule.is_empty() {
            let rotation = (self.week.saturating_sub(1) as usize) % schedule.len();
            schedule.rotate_left(rotation);
            schedule.truncate(6);
        }
        self.available_properties = schedule;
    }
}
