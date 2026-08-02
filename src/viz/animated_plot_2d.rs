use std::collections::HashMap;
use super::AnimationControl;
use plotly::{
    common::Title,
    layout::{Axis, Frame},
    layout::update_menu::{UpdateMenu, UpdateMenuType},
    Layout, Plot, Trace, Traces,
};

pub struct AnimatedPlot2D {
    title: String,
    xlabel: String,
    ylabel: String,
    xrange: Option<(f64, f64)>,
    yrange: Option<(f64, f64)>,
    traces: Traces,
    traces_id_map: HashMap<String, usize>,
    frames: Vec<Frame>,
    buttons: Vec<AnimationControl>,
}

impl AnimatedPlot2D {
    pub fn new(
        title: impl Into<String>,
        xlabel: impl Into<String>,
        ylabel: impl Into<String>,
        xrange: Option<(f64, f64)>,
        yrange: Option<(f64, f64)>,
    ) -> Self {
        Self {
            title: title.into(),
            xlabel: xlabel.into(),
            ylabel: ylabel.into(),
            xrange: xrange,
            yrange: yrange,
            traces: Traces::new(),
            traces_id_map: HashMap::new(),
            frames: Vec::new(),
            buttons: Vec::new(),
        }
    }

    pub fn add_traces<I, S>(
        mut self,
        traces: I
    ) -> Self
    where
        I: IntoIterator<Item = (S, Box<dyn Trace>)>,
        S: Into<String>,
    {
        for (id, trace) in traces {
            let id = id.into();
            if self.traces_id_map.contains_key(&id) {
                panic!("trace id already exists: {}", id);
            }
            self.traces_id_map.insert(id, self.traces.len());
            self.traces.push(trace);
        }
        self
    }

    pub fn generate_frames<F, I, S>(
        mut self,
        count: usize,
        mut next: F,
    ) -> Self
    where
        F: FnMut(usize) -> I,
        I: IntoIterator<Item = (S, Box<dyn Trace>)>,
        S: Into<String>,
    {
        self.frames.push(
            Frame::new().name("frame 0").data(self.traces.clone())
        );
        for i in 1..=count {
            let data = next(i);
            let mut ids = Vec::new();
            let mut traces = Traces::new();
            for (id, trace) in data {
                let idx = *self.traces_id_map.get(&id.into()).expect("trace id not found");
                traces.push(trace);
                ids.push(idx);
            }

            let frame = Frame::new()
                .name(format!("frame {i}"))
                .data(traces)
                .traces(ids);
            self.frames.push(frame);
        }
        self
    }

    pub fn add_buttons(mut self, buttons: impl IntoIterator<Item = AnimationControl>) -> Self {
        self.buttons.extend(buttons);
        self
    }

    pub fn build(self) -> Plot {
        let mut plot = Plot::new();

        plot.add_traces(self.traces.iter().cloned().collect());
        plot.add_frames(self.frames.as_slice());

        let mut x_axis = Axis::new().title(Title::with_text(self.xlabel));
        let mut y_axis = Axis::new().title(Title::with_text(self.ylabel));

        if self.xrange.is_some() {
            let (xmin, xmax) = self.xrange.unwrap();
            x_axis = x_axis.range(vec![xmin, xmax]).fixed_range(true);
        }

        if self.yrange.is_some() {
            let (ymin, ymax) = self.yrange.unwrap();
            y_axis = y_axis.range(vec![ymin, ymax]).fixed_range(true);
        }

        let mut layout = Layout::new()
            .title(Title::with_text(self.title))
            .x_axis(x_axis)
            .y_axis(y_axis)
            .width(900)
            .height(600);

        if !self.buttons.is_empty() {
            let updatemenu = UpdateMenu::new()
                .ty(UpdateMenuType::Buttons)
                .buttons(self.buttons.into_iter().map(AnimationControl::into_button).collect())
                .show_active(true)
                .visible(true);
            layout = layout.update_menus(vec![updatemenu]);
        }

        plot.set_layout(layout);
        plot
    }
}
