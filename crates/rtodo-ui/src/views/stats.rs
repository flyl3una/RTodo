//! 统计页：KPI、完成趋势、任务组进度、标签使用与汇报文本。

use crate::constants::{
    PERCENT_SCALE, PERCENT_SUFFIX, STATS_ALL_DAYS, STATS_MONTH_DAYS, STATS_WEEK_DAYS,
};
use crate::i18n::t;
use crate::state::{build_report, build_trend, now, StatsRange, StatsSummary};
use crate::theme;
use crate::views::widgets::{app_button, caption, panel, section_label, stat_card};
use crate::views::Workspace;
use gpui_kit::component::button::ButtonVariants as _;
use gpui_kit::component::notification::Notification;
use gpui_kit::component::progress::Progress;
use gpui_kit::component::{
    h_flex, label::Label, v_flex, ActiveTheme as _, Sizable as _, StyledExt as _, WindowExt,
};
use gpui_kit::prelude::*;
use gpui_kit::{div, px, AnyElement, ClipboardItem, Context, SharedString};

impl Workspace {
    /// 渲染统计页。
    pub(crate) fn render_stats(&self, cx: &mut Context<Self>) -> AnyElement {
        let todos = self.store.todos();
        let timestamp = now();
        let summary = StatsSummary::from_todos(todos, timestamp);
        let groups = self.store.groups();
        let tags = self.store.tags();

        let group_stats: Vec<(String, usize, usize, u32)> = groups
            .iter()
            .map(|group| {
                let items: Vec<_> = todos
                    .iter()
                    .filter(|todo| todo.group_id == Some(group.id))
                    .collect();
                let total = items.len();
                let done = items.iter().filter(|todo| todo.status.is_done()).count();
                (group.name.clone(), done, total, group.color)
            })
            .collect();

        let tag_stats: Vec<(String, usize, u32)> = tags
            .iter()
            .map(|tag| {
                let count = todos
                    .iter()
                    .filter(|todo| todo.tag_ids.contains(&tag.id))
                    .count();
                (tag.name.clone(), count, tag.color)
            })
            .collect();

        let days = match self.state.stats_range {
            StatsRange::Week => STATS_WEEK_DAYS,
            StatsRange::Month => STATS_MONTH_DAYS,
            StatsRange::All => STATS_ALL_DAYS,
        };
        let trend = build_trend(todos, timestamp, days);

        let report_group_stats: Vec<(String, usize)> = group_stats
            .iter()
            .map(|(name, _, total, _)| (name.clone(), *total))
            .collect();
        let report_tag_stats: Vec<(String, usize)> = tag_stats
            .iter()
            .map(|(name, count, _)| (name.clone(), *count))
            .collect();
        let report_text = build_report(&summary, &report_group_stats, &report_tag_stats);

        let mut range_buttons = h_flex().gap_2();
        for (range, key) in [
            (StatsRange::Week, "stats.thisWeek"),
            (StatsRange::Month, "stats.thisMonth"),
            (StatsRange::All, "stats.customRange"),
        ] {
            let active = self.state.stats_range == range;
            range_buttons = range_buttons.child(
                crate::views::widgets::chip_button(
                    cx,
                    SharedString::from(format!("stats-range-{key}")),
                    t(key),
                    active,
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.stats_range = range;
                    cx.notify();
                })),
            );
        }

        let kpi = h_flex()
            .gap_3()
            .flex_wrap()
            .child(stat_card(
                cx,
                t("stats.total"),
                summary.total.to_string(),
                theme::PRIMARY,
            ))
            .child(stat_card(
                cx,
                t("stats.completed"),
                summary.completed.to_string(),
                theme::SUCCESS,
            ))
            .child(stat_card(
                cx,
                t("stats.inProgress"),
                summary.in_progress.to_string(),
                theme::WARNING,
            ))
            .child(stat_card(
                cx,
                t("stats.overdue"),
                summary.overdue.to_string(),
                theme::DANGER,
            ))
            .child(stat_card(
                cx,
                t("stats.completionRate"),
                format!(
                    "{:.1}{}",
                    summary.completion_rate * PERCENT_SCALE,
                    PERCENT_SUFFIX
                ),
                theme::PRIMARY,
            ));

        let mut content = v_flex().gap_4().child(kpi);

        if self.state.stats_report_mode {
            content = content.child(
                panel(cx)
                    .child(section_label(t("stats.report")))
                    .child(
                        div()
                            .text_sm()
                            .whitespace_normal()
                            .child(Label::new(SharedString::from(report_text.clone()))),
                    )
                    .child(
                        app_button(cx, "stats-copy")
                            .small()
                            .primary()
                            .label(t("common.copy"))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(
                                    this.report_text_for_copy(),
                                ));
                                window.push_notification(
                                    Notification::success(t("messages.success")),
                                    cx,
                                );
                            })),
                    ),
            );
        } else {
            content = content
                .child(self.render_trend(&trend, cx))
                .child(
                    h_flex()
                        .gap_4()
                        .items_start()
                        .child(
                            panel(cx)
                                .flex_1()
                                .child(section_label(t("stats.groupDistribution")))
                                .children(group_stats.iter().map(|(name, done, total, color)| {
                                    let ratio = if *total == 0 {
                                        0.0
                                    } else {
                                        *done as f32 / *total as f32
                                    };
                                    v_flex()
                                        .gap_1()
                                        .child(
                                            h_flex()
                                                .justify_between()
                                                .child(
                                                    h_flex()
                                                        .gap_2()
                                                        .items_center()
                                                        .child(
                                                            div()
                                                                .w(px(7.0))
                                                                .h(px(7.0))
                                                                .rounded_full()
                                                                .bg(theme::color(*color)),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .child(Label::new(name.clone())),
                                                        ),
                                                )
                                                .child(caption(SharedString::from(format!(
                                                    "{done}/{total}"
                                                )))),
                                        )
                                        .child(
                                            Progress::new(SharedString::from(format!(
                                                "group-progress-{name}"
                                            )))
                                            .value(ratio * PERCENT_SCALE)
                                            .w_full(),
                                        )
                                        .into_any_element()
                                })),
                        )
                        .child(
                            panel(cx)
                                .flex_1()
                                .child(section_label(t("stats.tagUsage")))
                                .child(h_flex().gap_2().flex_wrap().children(
                                    tag_stats.iter().map(|(name, count, color)| {
                                        h_flex()
                                            .gap_1()
                                            .items_center()
                                            .px(px(8.0))
                                            .py(px(3.0))
                                            .rounded_full()
                                            .bg(cx.theme().muted)
                                            .child(
                                                div()
                                                    .w(px(6.0))
                                                    .h(px(6.0))
                                                    .rounded_full()
                                                    .bg(theme::color(*color)),
                                            )
                                            .child(caption(SharedString::from(format!(
                                                "{name} {count}"
                                            ))))
                                            .into_any_element()
                                    }),
                                )),
                        ),
                )
                .child(
                    panel(cx)
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(section_label(t("stats.report")))
                                .child(
                                    app_button(cx, "stats-copy-2")
                                        .small()
                                        .label(t("common.copy"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            cx.write_to_clipboard(ClipboardItem::new_string(
                                                this.report_text_for_copy(),
                                            ));
                                            window.push_notification(
                                                Notification::success(t("messages.success")),
                                                cx,
                                            );
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .whitespace_normal()
                                .child(Label::new(SharedString::from(report_text))),
                        ),
                );
        }

        v_flex()
            .flex_1()
            .min_h_0()
            .w_full()
            .child(
                h_flex()
                    .h(px(56.0))
                    .flex_shrink_0()
                    .w_full()
                    .px(px(20.0))
                    .items_center()
                    .justify_between()
                    .border_b_1()
                    .border_color(cx.theme().border)
                    .child(
                        div()
                            .text_lg()
                            .font_bold()
                            .child(Label::new(t("stats.title"))),
                    )
                    .child(
                        h_flex().gap_2().items_center().child(range_buttons).child(
                            app_button(cx, "stats-view-toggle")
                                .small()
                                .when(self.state.stats_report_mode, |this| this.primary())
                                .label(if self.state.stats_report_mode {
                                    t("stats.viewModeDashboard")
                                } else {
                                    t("stats.viewModeReport")
                                })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.stats_report_mode = !this.state.stats_report_mode;
                                    cx.notify();
                                })),
                        ),
                    ),
            )
            .child(
                div()
                    .id("stats-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .p_6()
                    .child(content),
            )
            .into_any_element()
    }

    fn render_trend(
        &self,
        trend: &[crate::state::TrendPoint],
        cx: &mut Context<Self>,
    ) -> AnyElement {
        use gpui_kit::component::chart::BarChart;

        let total_created: u32 = trend.iter().map(|point| point.created).sum();
        let total_completed: u32 = trend.iter().map(|point| point.completed).sum();
        let chart = BarChart::new(trend.to_vec())
            .id("stats-trend-chart")
            .band(|point| SharedString::from(point.label.clone()))
            .value(|point| point.completed as f64)
            .label(|point| SharedString::from(point.completed.to_string()))
            .value_axis(true)
            .grid(true)
            .corner_radii(px(3.0));

        panel(cx)
            .child(
                h_flex()
                    .justify_between()
                    .items_center()
                    .child(section_label(t("stats.completionTrend")))
                    .child(
                        h_flex()
                            .gap_3()
                            .items_center()
                            .child(caption(SharedString::from(format!(
                                "{} {total_created}",
                                t("stats.created")
                            ))))
                            .child(
                                h_flex()
                                    .gap_1()
                                    .items_center()
                                    .child(
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded(px(2.0))
                                            .bg(theme::accent()),
                                    )
                                    .child(caption(SharedString::from(format!(
                                        "{} {total_completed}",
                                        t("stats.completed")
                                    )))),
                            ),
                    ),
            )
            .child(div().h(px(240.0)).w_full().child(chart))
            .into_any_element()
    }

    fn report_text_for_copy(&self) -> String {
        let todos = self.store.todos();
        let timestamp = now();
        let summary = StatsSummary::from_todos(todos, timestamp);
        let groups: Vec<(String, usize)> = self
            .store
            .groups()
            .iter()
            .map(|group| {
                let total = todos
                    .iter()
                    .filter(|todo| todo.group_id == Some(group.id))
                    .count();
                (group.name.clone(), total)
            })
            .collect();
        let tags: Vec<(String, usize)> = self
            .store
            .tags()
            .iter()
            .map(|tag| {
                let count = todos
                    .iter()
                    .filter(|todo| todo.tag_ids.contains(&tag.id))
                    .count();
                (tag.name.clone(), count)
            })
            .collect();
        build_report(&summary, &groups, &tags)
    }
}
