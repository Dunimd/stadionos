/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html.
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use alloc::vec::Vec;
use alloc::string::String;
use alloc::string::ToString;

// use crate::graphics::mesh::Mesh;
use crate::graphics::transform::Transform2D;

/// 动画插值类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterpolationType {
    Linear,
    Step,
    Cubic,
    Bezier,
}

/// 关键帧
#[derive(Debug, Clone)]
pub struct Keyframe<T> {
    time: f32,
    value: T,
    interpolation: InterpolationType,
}

impl<T> Keyframe<T> {
    pub fn new(time: f32, value: T, interpolation: InterpolationType) -> Self {
        Self {
            time,
            value,
            interpolation,
        }
    }

    pub fn time(&self) -> f32 {
        self.time
    }

    pub fn value(&self) -> &T {
        &self.value
    }

    pub fn interpolation(&self) -> InterpolationType {
        self.interpolation
    }
}

/// 动画轨道
#[derive(Debug, Clone)]
pub struct AnimationTrack<T> {
    name: String,
    keyframes: Vec<Keyframe<T>>,
    duration: f32,
}

impl<T> AnimationTrack<T> {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            keyframes: Vec::new(),
            duration: 0.0,
        }
    }

    pub fn add_keyframe(&mut self, keyframe: Keyframe<T>) {
        self.keyframes.push(keyframe);
        self.keyframes.sort_by(|a, b| a.time.partial_cmp(&b.time).unwrap());
        self.duration = self.keyframes.last().map(|k| k.time).unwrap_or(0.0);
    }

    pub fn sample(&self, time: f32) -> Option<T>
    where
        T: Clone + core::ops::Add<Output = T> + core::ops::Sub<Output = T> + core::ops::Mul<f32, Output = T>,
    {
        if self.keyframes.is_empty() {
            return None;
        }

        let time = time.clamp(0.0, self.duration);

        // 找到前后关键帧
        let mut prev = None;
        let mut next = None;

        for keyframe in &self.keyframes {
            if keyframe.time <= time {
                prev = Some(keyframe);
            } else {
                next = Some(keyframe);
                break;
            }
        }

        match (prev, next) {
            (Some(prev), Some(next)) => {
                let t = (time - prev.time) / (next.time - prev.time);
                match prev.interpolation {
                    InterpolationType::Linear => {
                        let value = prev.value.clone() + (next.value.clone() - prev.value.clone()) * t;
                        Some(value)
                    }
                    InterpolationType::Step => Some(prev.value.clone()),
                    InterpolationType::Cubic => {
                        // 简单的三次插值
                        // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
                        // 理由：当前实现使用的是线性插值，并非真正的三次插值，属于空壳实现
                        let value = prev.value.clone() + (next.value.clone() - prev.value.clone()) * t;
                        Some(value)
                    }
                    InterpolationType::Bezier => {
                        // 简单的贝塞尔插值
                        // !!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!
                        // 理由：当前实现使用的是线性插值，并非真正的贝塞尔插值，属于空壳实现
                        let value = prev.value.clone() + (next.value.clone() - prev.value.clone()) * t;
                        Some(value)
                    }
                }
            }
            (Some(prev), None) => Some(prev.value.clone()),
            (None, Some(next)) => Some(next.value.clone()),
            _ => None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn duration(&self) -> f32 {
        self.duration
    }

    pub fn keyframes(&self) -> &[Keyframe<T>] {
        &self.keyframes
    }
}

/// 变换动画轨道
pub type TransformTrack = AnimationTrack<Transform2D>;

/// 浮点动画轨道
pub type FloatTrack = AnimationTrack<f32>;

/// 向量动画轨道
pub type Vec2Track = AnimationTrack<[f32; 2]>;

/// 颜色动画轨道
pub type ColorTrack = AnimationTrack<[f32; 4]>;

/// 动画剪辑
#[derive(Debug, Clone)]
pub struct AnimationClip {
    name: String,
    duration: f32,
    transform_tracks: Vec<TransformTrack>,
    float_tracks: Vec<FloatTrack>,
    vec2_tracks: Vec<Vec2Track>,
    color_tracks: Vec<ColorTrack>,
}

impl AnimationClip {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            duration: 0.0,
            transform_tracks: Vec::new(),
            float_tracks: Vec::new(),
            vec2_tracks: Vec::new(),
            color_tracks: Vec::new(),
        }
    }

    pub fn add_transform_track(&mut self, track: TransformTrack) {
        self.duration = self.duration.max(track.duration());
        self.transform_tracks.push(track);
    }

    pub fn add_float_track(&mut self, track: FloatTrack) {
        self.duration = self.duration.max(track.duration());
        self.float_tracks.push(track);
    }

    pub fn add_vec2_track(&mut self, track: Vec2Track) {
        self.duration = self.duration.max(track.duration());
        self.vec2_tracks.push(track);
    }

    pub fn add_color_track(&mut self, track: ColorTrack) {
        self.duration = self.duration.max(track.duration());
        self.color_tracks.push(track);
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn duration(&self) -> f32 {
        self.duration
    }

    pub fn transform_tracks(&self) -> &[TransformTrack] {
        &self.transform_tracks
    }

    pub fn float_tracks(&self) -> &[FloatTrack] {
        &self.float_tracks
    }

    pub fn vec2_tracks(&self) -> &[Vec2Track] {
        &self.vec2_tracks
    }

    pub fn color_tracks(&self) -> &[ColorTrack] {
        &self.color_tracks
    }
}

/// 动画状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationState {
    Stopped,
    Playing,
    Paused,
}

/// 动画播放模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnimationMode {
    Once,
    Loop,
    PingPong,
}

/// 动画播放器
#[derive(Debug, Clone)]
pub struct AnimationPlayer {
    clip: Option<AnimationClip>,
    time: f32,
    speed: f32,
    state: AnimationState,
    mode: AnimationMode,
    weight: f32,
}

impl AnimationPlayer {
    pub fn new() -> Self {
        Self {
            clip: None,
            time: 0.0,
            speed: 1.0,
            state: AnimationState::Stopped,
            mode: AnimationMode::Loop,
            weight: 1.0,
        }
    }

    pub fn play(&mut self, clip: AnimationClip) {
        self.clip = Some(clip);
        self.time = 0.0;
        self.state = AnimationState::Playing;
    }

    pub fn pause(&mut self) {
        self.state = AnimationState::Paused;
    }

    pub fn resume(&mut self) {
        if self.clip.is_some() {
            self.state = AnimationState::Playing;
        }
    }

    pub fn stop(&mut self) {
        self.state = AnimationState::Stopped;
        self.time = 0.0;
    }

    pub fn update(&mut self, delta_time: f32) {
        if self.state != AnimationState::Playing {
            return;
        }

        if let Some(ref clip) = self.clip {
            self.time += delta_time * self.speed;

            match self.mode {
                AnimationMode::Once => {
                    if self.time >= clip.duration() {
                        self.time = clip.duration();
                        self.state = AnimationState::Stopped;
                    }
                }
                AnimationMode::Loop => {
                    if clip.duration() > 0.0 {
                        self.time = self.time % clip.duration();
                    }
                }
                AnimationMode::PingPong => {
                    let duration = clip.duration();
                    if duration > 0.0 {
                        let cycle = (self.time / duration) as i32;
                        let t = self.time % duration;
                        if cycle % 2 == 0 {
                            self.time = t;
                        } else {
                            self.time = duration - t;
                        }
                    }
                }
            }
        }
    }

    pub fn set_time(&mut self, time: f32) {
        if let Some(ref clip) = self.clip {
            self.time = time.clamp(0.0, clip.duration());
        }
    }

    pub fn set_speed(&mut self, speed: f32) {
        self.speed = speed;
    }

    pub fn set_mode(&mut self, mode: AnimationMode) {
        self.mode = mode;
    }

    pub fn set_weight(&mut self, weight: f32) {
        self.weight = weight.clamp(0.0, 1.0);
    }

    pub fn time(&self) -> f32 {
        self.time
    }

    pub fn speed(&self) -> f32 {
        self.speed
    }

    pub fn state(&self) -> AnimationState {
        self.state
    }

    pub fn mode(&self) -> AnimationMode {
        self.mode
    }

    pub fn weight(&self) -> f32 {
        self.weight
    }

    pub fn is_playing(&self) -> bool {
        self.state == AnimationState::Playing
    }

    pub fn is_paused(&self) -> bool {
        self.state == AnimationState::Paused
    }

    pub fn is_stopped(&self) -> bool {
        self.state == AnimationState::Stopped
    }

    pub fn clip(&self) -> Option<&AnimationClip> {
        self.clip.as_ref()
    }
}

/// 动画混合器
#[derive(Debug, Clone)]
pub struct AnimationMixer {
    players: Vec<AnimationPlayer>,
    blend_weights: Vec<f32>,
}

impl AnimationMixer {
    pub fn new() -> Self {
        Self {
            players: Vec::new(),
            blend_weights: Vec::new(),
        }
    }

    pub fn add_player(&mut self, player: AnimationPlayer) -> usize {
        self.players.push(player);
        self.blend_weights.push(1.0);
        self.players.len() - 1
    }

    pub fn remove_player(&mut self, index: usize) -> Option<AnimationPlayer> {
        if index < self.players.len() {
            self.blend_weights.remove(index);
            Some(self.players.remove(index))
        } else {
            None
        }
    }

    pub fn get_player(&self, index: usize) -> Option<&AnimationPlayer> {
        self.players.get(index)
    }

    pub fn get_player_mut(&mut self, index: usize) -> Option<&mut AnimationPlayer> {
        self.players.get_mut(index)
    }

    pub fn update(&mut self, delta_time: f32) {
        for player in &mut self.players {
            player.update(delta_time);
        }
    }

    pub fn normalize_weights(&mut self) {
        let total: f32 = self.blend_weights.iter().sum();
        if total > 0.0 {
            for weight in &mut self.blend_weights {
                *weight /= total;
            }
        }
    }
}