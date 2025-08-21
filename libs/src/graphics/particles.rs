/*
 * Copyright © 2024-2025 Wenze Wei
 *
 * This file is part of StadionOS.
 *
 * This Source Code Form is subject to the terms of the GNU General Public License, v. 2.0.
 * You can obtain a copy of the GPL at
 * https://www.gnu.org/licenses/old-licenses/gpl-2.0.html
 *
 * Software distributed under the License is distributed on an "AS IS" basis,
 * WITHOUT WARRANTY OF ANY KIND, either express or implied. See the License for
 * the specific language governing rights and limitations under the License.
 */

use alloc::vec::Vec;
use crate::graphics::Color;
use crate::math::{Vec2, Vec3};

/// 粒子发射器类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EmitterType {
    Point,
    Box,
    Sphere,
    Cone,
    Ring,
}

/// 粒子混合模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlendMode {
    Normal,
    Additive,
    Multiply,
    Screen,
}

/// 粒子数据
#[derive(Debug, Clone)]
pub struct Particle {
    pub position: Vec3,
    pub velocity: Vec3,
    pub acceleration: Vec3,
    pub color: Color,
    pub start_color: Color,
    pub end_color: Color,
    pub size: f32,
    pub start_size: f32,
    pub end_size: f32,
    pub rotation: f32,
    pub angular_velocity: f32,
    pub lifetime: f32,
    pub age: f32,
    pub mass: f32,
    pub active: bool,
    pub tex_coord: Vec2,
}

impl Particle {
    pub fn new() -> Self {
        Self {
            position: Vec3::zero(),
            velocity: Vec3::zero(),
            acceleration: Vec3::zero(),
            color: Color::white(),
            start_color: Color::white(),
            end_color: Color::white(),
            size: 1.0,
            start_size: 1.0,
            end_size: 1.0,
            rotation: 0.0,
            angular_velocity: 0.0,
            lifetime: 1.0,
            age: 0.0,
            mass: 1.0,
            active: true,
            tex_coord: Vec2::zero(),
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        if !self.active {
            return;
        }

        self.age += delta_time;
        if self.age >= self.lifetime {
            self.active = false;
            return;
        }

        let t = self.age / self.lifetime;
        
        // 更新位置
        self.velocity = self.velocity + self.acceleration * delta_time;
        self.position = self.position + self.velocity * delta_time;
        
        // 更新颜色
        self.color = self.start_color.lerp(&self.end_color, t);
        
        // 更新大小
        self.size = self.start_size + (self.end_size - self.start_size) * t;
        
        // 更新旋转
        self.rotation += self.angular_velocity * delta_time;
    }
}

/// 粒子发射器配置
#[derive(Debug, Clone)]
pub struct EmitterConfig {
    pub emitter_type: EmitterType,
    pub position: Vec3,
    pub direction: Vec3,
    pub spread: f32,
    pub speed_min: f32,
    pub speed_max: f32,
    pub rate: f32,
    pub max_particles: usize,
    pub lifetime_min: f32,
    pub lifetime_max: f32,
    pub start_size_min: f32,
    pub start_size_max: f32,
    pub end_size_min: f32,
    pub end_size_max: f32,
    pub start_color: Color,
    pub end_color: Color,
    pub gravity: Vec3,
    pub wind: Vec3,
    pub blend_mode: BlendMode,
}

impl Default for EmitterConfig {
    fn default() -> Self {
        Self {
            emitter_type: EmitterType::Point,
            position: Vec3::zero(),
            direction: Vec3::up(),
            spread: 0.5,
            speed_min: 1.0,
            speed_max: 3.0,
            rate: 10.0,
            max_particles: 1000,
            lifetime_min: 1.0,
            lifetime_max: 3.0,
            start_size_min: 0.1,
            start_size_max: 0.5,
            end_size_min: 0.0,
            end_size_max: 0.1,
            start_color: Color::white(),
            end_color: Color::transparent(),
            gravity: Vec3::new(0.0, -9.8, 0.0),
            wind: Vec3::zero(),
            blend_mode: BlendMode::Additive,
        }
    }
}

/// 粒子系统
pub struct ParticleSystem {
    particles: Vec<Particle>,
    config: EmitterConfig,
    active_particles: usize,
    emission_timer: f32,
    #[allow(dead_code)]
    transform: (),
}

impl ParticleSystem {
    pub fn new(config: EmitterConfig) -> Self {
        Self {
            particles: Vec::with_capacity(config.max_particles),
            config,
            active_particles: 0,
            emission_timer: 0.0,
            transform: (),
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        // 发射新粒子
        self.emission_timer += delta_time;
        let _emission_rate = self.config.rate * delta_time;
        
        while self.emission_timer >= 1.0 && self.active_particles < self.config.max_particles {
            self.emit_particle();
            self.emission_timer -= 1.0;
        }

        // 更新现有粒子
        for particle in &mut self.particles {
            particle.update(delta_time);
        }

        // 清理非活动粒子
        self.particles.retain(|p| p.active);
        self.active_particles = self.particles.len();
    }

    fn emit_particle(&mut self) {
        let mut particle = Particle::new();
        
        // 设置初始属性
        particle.position = self.config.position;
        particle.lifetime = self.rand_range(self.config.lifetime_min, self.config.lifetime_max);
        particle.start_size = self.rand_range(self.config.start_size_min, self.config.start_size_max);
        particle.end_size = self.rand_range(self.config.end_size_min, self.config.end_size_max);
        particle.start_color = self.config.start_color;
        particle.end_color = self.config.end_color;
        
        // 设置速度
        let speed = self.rand_range(self.config.speed_min, self.config.speed_max);
        let direction = self.random_direction();
        particle.velocity = direction * speed;
        
        // 设置加速度
        particle.acceleration = self.config.gravity + self.config.wind;
        
        self.particles.push(particle);
    }

    fn rand_range(&self, min: f32, max: f32) -> f32 {
        // 简化的随机数生成
        min + (max - min) * 0.5
    }

    fn random_direction(&self) -> Vec3 {
        // 简化的随机方向生成
        Vec3::new(
            (rand() % 1000) as f32 / 1000.0 - 0.5,
            (rand() % 1000) as f32 / 1000.0 - 0.5,
            (rand() % 1000) as f32 / 1000.0 - 0.5,
        ).normalize()
    }

    pub fn set_position(&mut self, position: Vec3) {
        self.config.position = position;
    }

    pub fn set_direction(&mut self, direction: Vec3) {
        self.config.direction = direction;
    }

    pub fn burst(&mut self, count: usize) {
        for _ in 0..count.min(self.config.max_particles - self.active_particles) {
            self.emit_particle();
        }
    }

    pub fn clear(&mut self) {
        self.particles.clear();
        self.active_particles = 0;
    }

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    }

    pub fn active_count(&self) -> usize {
        self.active_particles
    }
}

/// 简化的随机数生成器
fn rand() -> u32 {
    static mut SEED: u32 = 123456789;
    unsafe {
        SEED = SEED.wrapping_mul(1103515245).wrapping_add(12345);
        SEED
    }
}