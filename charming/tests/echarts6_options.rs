use charming::{
    Chart,
    component::{
        Aria, AriaData, AriaLabel, Axis, Calendar, Decal, DecalItem, Grid, Matrix, MatrixCell,
        MatrixCells, MatrixDimension, MatrixDimensionCell, MatrixDimensionLevel, Toolbox,
        VisualMap,
    },
    datatype::DataPointItem,
    dim,
    element::{
        AnimationTime, AxisLabel, AxisType, Blur, BlurScope, CoordinateSystem,
        CoordinateSystemUsage, Cursor, DimensionEncode, DivideShape, Easing, Emphasis, Formatter,
        ItemStyle, JsFunction, MarkArea, MarkAreaData, MarkLine, MarkLineVariant, MarkPoint,
        Select, SelectedMode, SeriesKey, Symbol, TimeFormatterEntry, TimeFormatterValue, TimeUnit,
        UniversalTransition,
    },
    series::{
        Bar, Candlestick, Chord, ChordEdge, ChordNode, Custom, Line, LineEventTarget, Lines, Map,
        MapData, Pie, ProgressiveChunkMode, Scatter, Treemap, TreemapNode,
    },
    val,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;

fn roundtrip(chart: Chart) -> Value {
    let json = serde_json::to_value(&chart).unwrap();
    let restored: Chart = serde_json::from_value(json.clone()).unwrap();
    assert_eq!(serde_json::to_value(&restored).unwrap(), json);
    // Exercise the renderer's typed source walk as well as ordinary JSON serde.
    restored.to_javascript().unwrap();
    json
}

#[test]
fn item_style_decals_roundtrip_alongside_aria_patterns() {
    let defaults = Decal::new()
        .show(true)
        .decals(vec![DecalItem::new().symbol(Symbol::Circle)]);
    let triangle = DecalItem::new().symbol(Symbol::Triangle).symbol_size(0.5);
    let diamond = DecalItem::new().symbol(Symbol::Diamond);
    let bars = Bar::new()
        .item_style(ItemStyle::new().decal(triangle))
        .data(vec![
            DataPointItem::new(1).item_style(ItemStyle::new().decal(diamond)),
            DataPointItem::new(2).item_style(ItemStyle::new().color("blue")),
        ]);
    let json = roundtrip(
        Chart::new()
            .aria(Aria::new().enabled(true).decal(defaults))
            .series(bars),
    );
    assert_eq!(
        json["aria"]["decal"],
        json!({"show": true, "decals": [{"symbol": "circle"}]})
    );
    let series = &json["series"][0];
    assert_eq!(
        series["itemStyle"]["decal"],
        json!({"symbol": "triangle", "symbolSize": 0.5})
    );
    assert_eq!(
        series["data"][0]["itemStyle"]["decal"],
        json!({"symbol": "diamond"})
    );
    assert_eq!(series["data"][1]["itemStyle"], json!({"color": "blue"}));
}

#[test]
fn item_style_decal_roundtrips() {
    for decal in [
        json!({"symbol": "triangle", "symbolSize": 0.5, "dashArrayY": [2, 3]}),
        json!({"symbol": ["rect", "circle"], "dashArrayX": [[3, 2], 1]}),
    ] {
        let json = json!({"decal": decal});
        let style: ItemStyle = serde_json::from_value(json.clone()).unwrap();
        assert_eq!(serde_json::to_value(style).unwrap(), json);
    }

    for decal in [json!(null), json!("none")] {
        let style: ItemStyle = serde_json::from_value(json!({"decal": decal})).unwrap();
        assert_eq!(serde_json::to_value(style).unwrap(), json!({}));
    }
}

#[test]
fn visual_map_end_labels_roundtrip_in_display_order() {
    let json = roundtrip(
        Chart::new()
            .visual_map(VisualMap::new().text(vec!["High".to_owned(), "Low".to_owned()]))
            .visual_map(VisualMap::new()),
    );
    assert_eq!(json["visualMap"][0]["text"], json!(["High", "Low"]));
    assert!(json["visualMap"][1].get("text").is_none());
}

#[test]
fn visual_map_text_deserialization_boundaries() {
    let null: VisualMap = serde_json::from_value(json!({"text": null})).unwrap();
    assert!(serde_json::to_value(null).unwrap().get("text").is_none());

    let empty: VisualMap = serde_json::from_value(json!({"text": []})).unwrap();
    assert_eq!(serde_json::to_value(empty).unwrap()["text"], json!([]));

    for text in [json!("High"), json!(["High", 1]), json!(["High", null])] {
        assert!(serde_json::from_value::<VisualMap>(json!({"text": text})).is_err());
    }
}

#[test]
fn matrix_hierarchy_cells_and_calendar_placement_roundtrip() {
    let json = roundtrip(
        Chart::new()
            .calendar(Calendar::new().id("days").range("2026-11"))
            .calendar(Calendar::new().range("2026-12"))
            .matrix(
                Matrix::new()
                    .id("table")
                    .trigger_event(true)
                    .x(MatrixDimension::new()
                        .data(vec![MatrixDimensionCell::new().value("Group").children(
                            vec![
                                MatrixDimensionCell::from("A"),
                                MatrixDimensionCell::from("B"),
                            ],
                        )])
                        .levels(vec![Some(MatrixDimensionLevel::new().level_size(30))]))
                    .y(MatrixDimension::new().show(false).length(2usize))
                    .body(MatrixCells::new().data(vec![
                            MatrixCell::new()
                                .coord(vec![vec![0, 1], vec![0, 1]])
                                .merge_cells(true)
                                .value("Merged"),
                        ])),
            )
            .grid(
                Grid::new()
                    .coordinate_system(CoordinateSystem::Matrix)
                    .coordinate_system_usage(CoordinateSystemUsage::Box)
                    .matrix_id("table")
                    .coord(vec![0, 0]),
            )
            .toolbox(
                Toolbox::new()
                    .coordinate_system(CoordinateSystem::Calendar)
                    .calendar_id("days")
                    .coord("2026-11-04"),
            ),
    );
    assert_eq!(json["calendar"].as_array().unwrap().len(), 2);
    assert_eq!(
        json["matrix"][0]["x"]["data"][0]["children"][1]["value"],
        "B"
    );
    assert_eq!(
        json["matrix"][0]["body"]["data"][0]["coord"],
        json!([[0, 1], [0, 1]])
    );
    assert_eq!(json["grid"][0]["coordinateSystemUsage"], "box");
    assert_eq!(json["toolbox"]["calendarId"], "days");
}

#[test]
fn named_custom_and_explicit_function_keep_distinct_json_semantics() {
    let callback = JsFunction::from("function(){ return {type:'circle'}; }");
    let payload = json!({"text":"function(){ globalThis.noExecution = true; }", "nested":{"type":"function","source":"ordinary data"}});
    let json = roundtrip(
        Chart::new()
            .series(
                Custom::new()
                    .render_item("violin")
                    .item_payload(payload.as_object().unwrap().clone()),
            )
            .series(Custom::new().render_item(callback.clone()))
            .series(Custom::new().render_item("function(){ this is a name }")),
    );
    assert_eq!(json["series"][0]["renderItem"], "violin");
    assert_eq!(json["series"][0]["itemPayload"], payload);
    assert_eq!(
        json["series"][1]["renderItem"],
        serde_json::to_value(callback).unwrap()
    );
    assert_eq!(
        json["series"][2]["renderItem"],
        "function(){ this is a name }"
    );
}

#[test]
fn series_dispatch_time_dictionary_and_accessibility_preserve_new_branches() {
    let formatter = Formatter::from(BTreeMap::from([
        (TimeUnit::Year, TimeFormatterEntry::from("{yyyy}")),
        (
            TimeUnit::Day,
            TimeFormatterEntry::Upper(BTreeMap::from([(
                TimeUnit::Month,
                TimeFormatterValue::Levels(vec!["{MMM} {dd}".into(), "{dd}".into()]),
            )])),
        ),
    ]));
    let json = roundtrip(
        Chart::new()
            .x_axis(
                Axis::new()
                    .type_(AxisType::Time)
                    .axis_label(AxisLabel::new().formatter(formatter)),
            )
            .aria(
                Aria::new().label(
                    AriaLabel::new()
                        .enabled(true)
                        .data(AriaData::new().exclude_dimension_id(vec![1usize])),
                ),
            )
            .series(
                Chord::new()
                    .data(vec![ChordNode::new().name("A"), ChordNode::new().name("B")])
                    .links(vec![ChordEdge::new().source("A").target("B").value(2)]),
            )
            .series(Lines::new().data(vec![vec![vec![0.0, 0.0], vec![1.0, 1.0]]]))
            .series(
                Map::new()
                    .map("map")
                    .data(vec![MapData::new().name("Region").value(1).silent(true)]),
            )
            .series(Line::new().trigger_event(LineEventTarget::Line))
            .series(Line::new().trigger_event(LineEventTarget::Area))
            .series(Line::new().trigger_event(true))
            .series(Candlestick::new().data(vec![
                DataPointItem::new(vec![1, 2, 0, 3]).cursor(Cursor::Crosshair),
            ]))
            .series(
                Treemap::new().data(vec![TreemapNode::new().name("Root").children(vec![
            TreemapNode::new().name("Leaf").value(2).cursor(Cursor::Pointer)])]),
            ),
    );
    assert_eq!(
        json["xAxis"]["axisLabel"]["formatter"]["day"]["month"],
        json!(["{MMM} {dd}", "{dd}"])
    );
    assert_eq!(
        json["aria"]["label"]["data"]["excludeDimensionId"],
        json!([1])
    );
    assert_eq!(json["series"][0]["type"], "chord");
    assert_eq!(
        json["series"][1]["data"][0]["coords"],
        json!([[0.0, 0.0], [1.0, 1.0]])
    );
    assert_eq!(json["series"][2]["data"][0]["silent"], true);
    assert_eq!(json["series"][3]["triggerEvent"], "line");
    assert_eq!(json["series"][4]["triggerEvent"], "area");
    assert_eq!(json["series"][5]["triggerEvent"], true);
    assert_eq!(json["series"][6]["data"][0]["cursor"], "crosshair");
    assert_eq!(
        json["series"][7]["data"][0]["children"][0]["cursor"],
        "pointer"
    );
}

#[test]
fn pie_coordinate_system_keeps_the_existing_json_key() {
    let json =
        roundtrip(Chart::new().series(Pie::new().coordinate_system(CoordinateSystem::Calendar)));
    assert_eq!(
        json["series"][0],
        json!({"type": "pie", "coordinateSystem": "calendar"})
    );
}

#[test]
fn candlestick_omits_unset_options_and_ignores_old_coordinate_key() {
    let minimal = json!({"type": "candlestick"});
    let built = roundtrip(Chart::new().series(Candlestick::new()));
    assert_eq!(built["series"][0], minimal);

    let old = serde_json::from_value(json!({
        "series": [{"type": "candlestick", "coordiateSystem": "cartesian2d"}],
    }))
    .unwrap();
    assert_eq!(roundtrip(old)["series"][0], minimal);
}

#[test]
fn candlestick_options_roundtrip() {
    let json = roundtrip(
        Chart::new().series(
            Candlestick::new()
                .coordinate_system(CoordinateSystem::Cartesian2d)
                .coordinate_system_usage(CoordinateSystemUsage::Data)
                .coord(val!["Mon", 2])
                .x_axis_index(1)
                .x_axis_id("days")
                .y_axis_index(2)
                .y_axis_id("price")
                .bar_width("60%")
                .bar_min_width(2)
                .bar_max_width(14.5)
                .emphasis(Emphasis::new().blur_scope(BlurScope::CoordinateSystem))
                .blur(Blur::new().item_style(ItemStyle::new().opacity(0.5)))
                .select(Select::new().disabled(true))
                .large(true)
                .large_threshold(500)
                .progressive(200)
                .progressive_threshold(750)
                .progressive_chunk_mode(ProgressiveChunkMode::Mod)
                .dimensions(dim!["day", "open", "close", "low", "high"])
                .encode(
                    DimensionEncode::new()
                        .x("day")
                        .y(vec!["open", "close", "low", "high"]),
                )
                .data_group_id("prices")
                .mark_point(
                    MarkPoint::new()
                        .data(vec![("max", "High")])
                        .symbol_rotate(30),
                )
                .mark_line(
                    MarkLine::new()
                        .data(vec![MarkLineVariant::Simple(("average", "Average").into())]),
                )
                .mark_area(MarkArea::new().data(vec![(
                    MarkAreaData::new().x_axis("Mon"),
                    MarkAreaData::new().x_axis("Tue"),
                )]))
                .clip(false)
                .zlevel(1)
                .z(2)
                .silent(true)
                .animation_duration(200)
                .animation_easing("cubic-bezier(0.25, 0.1, 0.25, 1)"),
        ),
    );
    assert_eq!(
        json["series"][0],
        json!({
            "type": "candlestick",
            "coordinateSystem": "cartesian2d",
            "coordinateSystemUsage": "data",
            "coord": ["Mon", 2],
            "xAxisIndex": 1.0,
            "xAxisId": "days",
            "yAxisIndex": 2.0,
            "yAxisId": "price",
            "barWidth": "60%",
            "barMinWidth": 2,
            "barMaxWidth": 14.5,
            "emphasis": {"blurScope": "coordinateSystem"},
            "blur": {"itemStyle": {"opacity": 0.5}},
            "select": {"disabled": true},
            "large": true,
            "largeThreshold": 500.0,
            "progressive": 200.0,
            "progressiveThreshold": 750.0,
            "progressiveChunkMode": "mod",
            "dimensions": [
                {"name": "day"}, {"name": "open"}, {"name": "close"},
                {"name": "low"}, {"name": "high"}
            ],
            "encode": {"x": "day", "y": ["open", "close", "low", "high"]},
            "dataGroupId": "prices",
            "markPoint": {"data": [{"type": "max", "name": "High"}], "symbolRotate": 30.0},
            "markLine": {"data": [{"type": "average", "name": "Average"}]},
            "markArea": {"data": [[{"xAxis": "Mon"}, {"xAxis": "Tue"}]]},
            "clip": false,
            "zlevel": 1.0,
            "z": 2.0,
            "silent": true,
            "animationDuration": 200.0,
            "animationEasing": "cubic-bezier(0.25, 0.1, 0.25, 1)",
        })
    );
}

#[test]
fn bar_pointer_and_layering_options_roundtrip() {
    let json = roundtrip(
        Chart::new()
            .series(Bar::new().data(vec![8]))
            .series(Bar::new().silent(false).z(0).zlevel(0))
            .series(
                Bar::new()
                    .silent(true)
                    .z(2.5)
                    .zlevel(1.0)
                    .data(vec![3, 5, 2]),
            ),
    );
    assert_eq!(
        json["series"],
        json!([
            {
                "type": "bar",
                "data": [8]
            },
            {
                "type": "bar",
                "silent": false,
                "z": 0.0,
                "zlevel": 0.0
            },
            {
                "type": "bar",
                "silent": true,
                "z": 2.5,
                "zlevel": 1.0,
                "data": [3, 5, 2]
            }
        ])
    );
}

#[test]
fn series_interactions_keep_defaults_and_accept_boolean_options() {
    let minimal = roundtrip(
        Chart::new()
            .series(Bar::new())
            .series(Pie::new())
            .series(Line::new())
            .series(Scatter::new()),
    );
    assert_eq!(
        minimal["series"],
        json!([{"type": "bar"}, {"type": "pie"}, {"type": "line"}, {"type": "scatter"}])
    );

    let select = Select::new().item_style(ItemStyle::new().color("#e76f51"));
    let styled = roundtrip(
        Chart::new()
            .series(Bar::new().select(select.clone()))
            .series(Pie::new().select(select.clone()))
            .series(Line::new().select(select.clone()))
            .series(Scatter::new().select(select)),
    );
    for series in styled["series"].as_array().unwrap() {
        assert_eq!(series["select"], json!({"itemStyle": {"color": "#e76f51"}}));
        assert!(series.get("selectedMode").is_none());
    }

    for enabled in [true, false] {
        let json = roundtrip(
            Chart::new()
                .series(
                    Bar::new()
                        .selected_mode(enabled)
                        .universal_transition(enabled),
                )
                .series(
                    Pie::new()
                        .selected_mode(enabled)
                        .universal_transition(enabled)
                        .selected_offset(12)
                        .pad_angle(2.5),
                )
                .series(
                    Line::new()
                        .selected_mode(enabled)
                        .universal_transition(enabled),
                )
                .series(
                    Scatter::new()
                        .selected_mode(enabled)
                        .universal_transition(enabled),
                ),
        );
        assert_eq!(
            json["series"],
            json!([
                {"type": "bar", "selectedMode": enabled, "universalTransition": enabled},
                {
                    "type": "pie",
                    "selectedMode": enabled,
                    "universalTransition": enabled,
                    "selectedOffset": 12.0,
                    "padAngle": 2.5,
                },
                {"type": "line", "selectedMode": enabled, "universalTransition": enabled},
                {"type": "scatter", "selectedMode": enabled, "universalTransition": enabled},
            ])
        );
    }
}

#[test]
fn selection_and_transition_use_native_json_shapes() {
    let select = Select::new().item_style(ItemStyle::new().color("#e76f51"));
    for (mode, expected) in [
        (true.into(), json!(true)),
        (false.into(), json!(false)),
        (SelectedMode::Single, json!("single")),
        (SelectedMode::Multiple, json!("multiple")),
        (SelectedMode::Series, json!("series")),
    ] {
        let json = roundtrip(
            Chart::new()
                .series(Candlestick::new().selected_mode(mode))
                .series(Bar::new().selected_mode(mode).select(select.clone()))
                .series(Pie::new().selected_mode(mode).select(select.clone()))
                .series(Line::new().selected_mode(mode).select(select.clone()))
                .series(Scatter::new().selected_mode(mode).select(select.clone())),
        );
        for index in 0..5 {
            assert_eq!(
                json["series"][index]["selectedMode"], expected,
                "series {index}"
            );
        }
        for series in &json["series"].as_array().unwrap()[1..] {
            assert_eq!(series["select"], json!({"itemStyle": {"color": "#e76f51"}}));
        }
    }

    for (transition, expected) in [
        (true.into(), json!(true)),
        (false.into(), json!(false)),
        (
            UniversalTransition::Options {
                enabled: None,
                series_key: Some(SeriesKey::String("price".into())),
                divide_shape: Some(DivideShape::Clone),
                delay: None,
            },
            json!({"seriesKey": "price", "divideShape": "clone"}),
        ),
    ] {
        let json = roundtrip(
            Chart::new()
                .series(Candlestick::new().universal_transition(transition.clone()))
                .series(Bar::new().universal_transition(transition.clone()))
                .series(Pie::new().universal_transition(transition.clone()))
                .series(Line::new().universal_transition(transition.clone()))
                .series(Scatter::new().universal_transition(transition)),
        );
        for index in 0..5 {
            assert_eq!(
                json["series"][index]["universalTransition"], expected,
                "series {index}"
            );
        }
    }
}

#[test]
fn series_transition_delay_keeps_each_callback_path() {
    let source = "function(index, count) { return index * 50; }";
    let transition = UniversalTransition::Options {
        enabled: Some(true),
        series_key: Some(SeriesKey::Array(vec!["fruit".into(), "sales".into()])),
        divide_shape: Some(DivideShape::Split),
        delay: Some(JsFunction::from(source)),
    };
    let chart = Chart::new()
        .series(Bar::new().universal_transition(transition.clone()))
        .series(Pie::new().universal_transition(transition.clone()))
        .series(Line::new().universal_transition(transition.clone()))
        .series(Scatter::new().universal_transition(transition));
    let json = roundtrip(chart);
    let script = serde_json::from_value::<Chart>(json.clone())
        .unwrap()
        .to_javascript()
        .unwrap();
    for index in 0..4 {
        assert_eq!(
            json["series"][index]["universalTransition"],
            json!({
                "enabled": true,
                "seriesKey": ["fruit", "sales"],
                "divideShape": "split",
                "delay": {"type": "function", "source": source},
            })
        );
        let path = format!(r#"option["series"][{index}]["universalTransition"]["delay"] = value;"#);
        assert!(script.contains(&path), "{path}");
    }
    assert_eq!(script.matches(&format!("(\n{source}\n),")).count(), 4);
}

#[test]
fn series_animation_options_roundtrip_and_keep_callback_paths() {
    let source = "function(index) { return (index ?? 0) * 10; }";
    let kinds = ["bar", "pie", "line", "scatter"];
    let time_fields = [
        "animationDuration",
        "animationDelay",
        "animationDurationUpdate",
        "animationDelayUpdate",
    ];
    for callbacks in [false, true] {
        let time = |number: i32| -> AnimationTime {
            if callbacks {
                JsFunction::from(source).into()
            } else {
                number.into()
            }
        };
        let json = roundtrip(
            Chart::new()
                .series(
                    Bar::new()
                        .animation(callbacks)
                        .animation_threshold(0)
                        .animation_duration(time(800))
                        .animation_easing(Easing::Linear)
                        .animation_delay(time(0))
                        .animation_duration_update(time(300))
                        .animation_easing_update(Easing::QuadraticOut)
                        .animation_delay_update(time(10)),
                )
                .series(
                    Pie::new()
                        .animation(callbacks)
                        .animation_threshold(0)
                        .animation_duration(time(800))
                        .animation_easing(Easing::Linear)
                        .animation_delay(time(0))
                        .animation_duration_update(time(300))
                        .animation_easing_update(Easing::QuadraticOut)
                        .animation_delay_update(time(10)),
                )
                .series(
                    Line::new()
                        .animation(callbacks)
                        .animation_threshold(0)
                        .animation_duration(time(800))
                        .animation_easing(Easing::Linear)
                        .animation_delay(time(0))
                        .animation_duration_update(time(300))
                        .animation_easing_update(Easing::QuadraticOut)
                        .animation_delay_update(time(10)),
                )
                .series(
                    Scatter::new()
                        .animation(callbacks)
                        .animation_threshold(0)
                        .animation_duration(time(800))
                        .animation_easing(Easing::Linear)
                        .animation_delay(time(0))
                        .animation_duration_update(time(300))
                        .animation_easing_update(Easing::QuadraticOut)
                        .animation_delay_update(time(10)),
                ),
        );
        let script = serde_json::from_value::<Chart>(json.clone())
            .unwrap()
            .to_javascript()
            .unwrap();
        for (index, kind) in kinds.into_iter().enumerate() {
            let mut expected = json!({
                "type": kind,
                "animation": callbacks,
                "animationThreshold": 0.0,
                "animationEasing": "linear",
                "animationEasingUpdate": "quadraticOut",
            });
            for (field, number) in time_fields.into_iter().zip([800.0, 0.0, 300.0, 10.0]) {
                expected[field] = if callbacks {
                    json!({"type": "function", "source": source})
                } else {
                    json!(number)
                };
                let path = format!(r#"option["series"][{index}]["{field}"] = value;"#);
                assert_eq!(script.contains(&path), callbacks, "{kind}.{field}");
            }
            assert_eq!(json["series"][index], expected);
        }
        let expected_calls = if callbacks { 16 } else { 0 };
        assert_eq!(
            script.matches(&format!("(\n{source}\n),")).count(),
            expected_calls
        );
    }
}

#[test]
fn series_animation_rejects_invalid_option_types() {
    for kind in ["bar", "pie", "line", "scatter"] {
        for (field, value) in [
            ("animation", json!("false")),
            ("animationThreshold", json!("3")),
            ("animationDuration", json!("function() {}")),
            (
                "animationDelay",
                json!({"type": "callback", "source": "function() {}"}),
            ),
            ("animationDurationUpdate", json!("function() {}")),
            (
                "animationDelayUpdate",
                json!({"type": "callback", "source": "function() {}"}),
            ),
            ("animationEasing", json!("unknown")),
            (
                "animationEasingUpdate",
                json!("cubic-bezier(0.25, 0.1, 0.25, 1)"),
            ),
        ] {
            let mut series = json!({"type": kind});
            series[field] = value.clone();
            assert!(
                serde_json::from_value::<Chart>(json!({"series": [series]})).is_err(),
                "{kind}.{field}: {value}"
            );
        }
    }
}

#[test]
fn candlestick_and_shared_mark_point_callbacks_keep_their_paths() {
    let source = "function() { return 12; }";
    let callback = JsFunction::from(source);
    let chart = Chart::new()
        .series(
            Candlestick::new()
                .animation_delay(callback.clone())
                .universal_transition(UniversalTransition::Options {
                    enabled: Some(true),
                    series_key: Some(SeriesKey::Array(vec!["open".into(), "close".into()])),
                    divide_shape: Some(DivideShape::Split),
                    delay: Some(callback.clone()),
                }),
        )
        .series(
            Line::new().mark_point(
                MarkPoint::new()
                    .data(vec![("max", "High")])
                    .symbol_rotate(callback.clone())
                    .symbol_keep_aspect(true)
                    .silent(true)
                    .animation(true)
                    .animation_threshold(50)
                    .animation_duration(200)
                    .animation_easing(Easing::Linear)
                    .animation_delay(10)
                    .animation_duration_update(300)
                    .animation_easing_update(Easing::QuadraticOut)
                    .animation_delay_update(callback),
            ),
        );
    let json = serde_json::to_value(&chart).unwrap();
    let function = json!({"type": "function", "source": source});
    assert_eq!(json["series"][0]["animationDelay"], function);
    assert_eq!(
        json["series"][0]["universalTransition"],
        json!({
            "enabled": true,
            "seriesKey": ["open", "close"],
            "divideShape": "split",
            "delay": function,
        })
    );
    assert_eq!(
        json["series"][1]["markPoint"],
        json!({
            "data": [{"type": "max", "name": "High"}],
            "symbolRotate": function,
            "symbolKeepAspect": true,
            "silent": true,
            "animation": true,
            "animationThreshold": 50.0,
            "animationDuration": 200.0,
            "animationEasing": "linear",
            "animationDelay": 10.0,
            "animationDurationUpdate": 300.0,
            "animationEasingUpdate": "quadraticOut",
            "animationDelayUpdate": function,
        })
    );
    let restored: Chart = serde_json::from_value(json).unwrap();
    assert_eq!(restored, chart);
    let script = restored.to_javascript().unwrap();
    for path in [
        r#"["series"][0]["animationDelay"]"#,
        r#"["series"][0]["universalTransition"]["delay"]"#,
        r#"["series"][1]["markPoint"]["symbolRotate"]"#,
        r#"["series"][1]["markPoint"]["animationDelayUpdate"]"#,
    ] {
        assert!(script.contains(&format!("option{path} = value;")), "{path}");
    }
    assert_eq!(script.matches(&format!("(\n{source}\n),")).count(), 4);
}

#[test]
fn bar_rejects_invalid_option_types() {
    for (field, value) in [
        ("silent", json!("true")),
        ("z", json!("2")),
        ("zlevel", json!("1")),
    ] {
        let mut series = json!({"type": "bar"});
        series[field] = value;
        assert!(
            serde_json::from_value::<Chart>(json!({"series": [series]})).is_err(),
            "{field}"
        );
    }
}

#[test]
fn candlestick_rejects_invalid_option_types() {
    for (field, value) in [
        ("xAxisId", json!(1)),
        ("barWidth", json!(false)),
        ("coord", json!({})),
        ("markPoint", json!({"symbolRotate": "30"})),
        ("markPoint", json!({"animationEasingUpdate": 300})),
    ] {
        let mut series = json!({"type": "candlestick"});
        series[field] = value;
        assert!(
            serde_json::from_value::<Chart>(json!({"series": [series]})).is_err(),
            "{field}"
        );
    }
}

#[test]
fn selection_and_transition_reject_invalid_option_types() {
    for (field, value) in [
        ("select", json!(42)),
        ("select", json!({"itemStyle": {"color": 42}})),
        ("selectedMode", json!(1)),
        ("selectedMode", json!("all")),
        ("selectedMode", json!({"single": null})),
        ("universalTransition", json!([true, "price", "clone", null])),
        ("universalTransition", json!({"enabled": "true"})),
        ("universalTransition", json!({"seriesKey": ["open", 1]})),
        ("universalTransition", json!({"divideShape": "merge"})),
        (
            "universalTransition",
            json!({"divideShape": {"clone": null}}),
        ),
        ("universalTransition", json!({"delay": "function() {}"})),
    ] {
        for kind in ["candlestick", "bar", "pie", "line", "scatter"] {
            let mut series = json!({"type": kind});
            series[field] = value.clone();
            assert!(
                serde_json::from_value::<Chart>(json!({"series": [series]})).is_err(),
                "{kind}.{field}: {value}"
            );
        }
    }
}
