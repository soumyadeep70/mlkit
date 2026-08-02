use plotly::layout::{
    update_menu::{Button, ButtonBuilder},
    Animation, AnimationMode, AnimationOptions, FrameSettings, TransitionSettings,
};

pub enum AnimationControl {
    Play {
        label: String,
        frame_duration_ms: usize,
        transition_duration_ms: usize,
    },
    Pause { label: String },
    Reset { label: String },
    JumpTo { label: String, frame_name: String },
    /// Escape hatch: supply a fully custom `Button` if the two variants
    /// above don't cover what you need (e.g. a "speed up" toggle that
    /// changes frame duration without restarting).
    Custom(Button),
}

impl AnimationControl {
    pub fn play(label: impl Into<String>) -> Self {
        Self::Play {
            label: label.into(),
            frame_duration_ms: 200,
            transition_duration_ms: 100,
        }
    }

    pub fn play_with_speed(label: impl Into<String>, frame_duration_ms: usize, transition_duration_ms: usize) -> Self {
        Self::Play {
            label: label.into(),
            frame_duration_ms,
            transition_duration_ms,
        }
    }

    pub fn pause(label: impl Into<String>) -> Self {
        Self::Pause { label: label.into() }
    }

    pub fn reset(label: impl Into<String>) -> Self {
        Self::Reset { label: label.into() }
    }

    pub fn into_button(self) -> Button {
        match self {
            AnimationControl::Play {
                label,
                frame_duration_ms,
                transition_duration_ms,
            } => ButtonBuilder::new()
                .label(label)
                .animation(
                    Animation::all_frames().options(
                        AnimationOptions::new()
                            .mode(AnimationMode::Immediate)
                            .frame(FrameSettings::new().duration(frame_duration_ms).redraw(false))
                            .transition(TransitionSettings::new().duration(transition_duration_ms))
                            .fromcurrent(true),
                    ),
                )
                .build()
                .unwrap(),

            AnimationControl::Pause { label } => ButtonBuilder::new()
                .label(label)
                .animation(Animation::pause())
                .build()
                .unwrap(),

            AnimationControl::Reset { label } => ButtonBuilder::new()
                .label(label)
                .animation(Animation::frames(vec!["frame 0".to_string()]).options(
                    AnimationOptions::new()
                        .mode(AnimationMode::Immediate)
                        .frame(FrameSettings::new().duration(0).redraw(true))
                        .transition(TransitionSettings::new().duration(0)),
                ))
                .build()
                .unwrap(),

            AnimationControl::JumpTo { label, frame_name } => ButtonBuilder::new()
                .label(label)
                .animation(
                    Animation::frames(vec![frame_name]).options(
                        AnimationOptions::new()
                            .mode(AnimationMode::Immediate)
                            .frame(FrameSettings::new().duration(0).redraw(true))
                            .transition(TransitionSettings::new().duration(0)),
                    ),
                )
                .build()
                .unwrap(),

            AnimationControl::Custom(button) => button,
        }
    }
}