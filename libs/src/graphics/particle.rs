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
use crate::graphics::color::Color;
use crate::graphics::transform::Transform2D;

/// 粒子发射器形状
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EmitterShape {
    Point,
    Line,
    Circle,
    Rectangle,
    Sphere,
    Cone,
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
    position: [f32; 3],
    velocity: [f32; 3],
    acceleration: [f32; 3],
    color: Color,
    start_color: Color,
    end_color: Color,
    size: f32,
    start_size: f32,
    end_size: f32,
    rotation: f32,
    angular_velocity: f32,
    lifetime: f32,
    age: f32,
    mass: f32,
    active: bool,
}

impl Particle {
    pub fn new() -> Self {
        Self {
            position: [0.0, 0.0, 0.0],
            velocity: [0.0, 0.0, 0.0],
            acceleration: [0.0, 0.0, 0.0],
            color: Color::rgb(1.0, 1.0, 1.0),
        start_color: Color::rgb(1.0, 1.0, 1.0),
        end_color: Color::rgb(1.0, 1.0, 1.0),
            size: 1.0,
            start_size: 1.0,
            end_size: 1.0,
            rotation: 0.0,
            angular_velocity: 0.0,
            lifetime: 1.0,
            age: 0.0,
            mass: 1.0,
            active: true,
        }
    }

    pub fn position(&self) -> [f32; 3] {
        self.position
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn color(&self) -> Color {
        self.color
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn size(&self) -> f32 {
        self.size
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn lifetime(&self) -> f32 {
        self.lifetime
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn age(&self) -> f32 {
        self.age
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn normalized_age(&self) -> f32 {
        if self.lifetime > 0.0 {
            (self.age / self.lifetime).clamp(0.0, 1.0)
        } else {
            1.0
        }
    }

    pub fn is_alive(&self) -> bool {
        self.active && self.age < self.lifetime
    }
}

/// 粒子发射器配置
#[derive(Debug, Clone)]
pub struct EmitterConfig {
    shape: EmitterShape,
    position: [f32; 3],
    direction: [f32; 3],
    spread: f32,
    emission_rate: f32,
    max_particles: usize,
    lifetime: (f32, f32),
    velocity: (f32, f32),
    acceleration: [f32; 3],
    size: (f32, f32),
    rotation: (f32, f32),
    color: (Color, Color),
    mass: (f32, f32),
    blend_mode: BlendMode,
}

impl Default for EmitterConfig {
    fn default() -> Self {
        Self {
            shape: EmitterShape::Point,
            position: [0.0, 0.0, 0.0],
            direction: [0.0, 1.0, 0.0],
            spread: 0.5,
            emission_rate: 100.0,
            max_particles: 1000,
            lifetime: (1.0, 3.0),
            velocity: (1.0, 5.0),
            acceleration: [0.0, -9.8, 0.0],
            size: (0.1, 1.0),
            rotation: (0.0, 360.0),
            color: (Color::rgb(1.0, 1.0, 1.0), Color::rgb(0.0, 0.0, 0.0)),
            mass: (0.1, 1.0),
            blend_mode: BlendMode::Additive,
        }
    }
}

/// 粒子系统
pub struct ParticleSystem {
    particles: Vec<Particle>,
    config: EmitterConfig,
    emission_accumulator: f32,
    active_particles: usize,
    transform: Transform2D,
}

impl ParticleSystem {
    pub fn new(config: EmitterConfig) -> Self {
        Self {
            particles: Vec::with_capacity(config.max_particles),
            config,
            emission_accumulator: 0.0,
            active_particles: 0,
            transform: Transform2D::IDENTITY,
        }
    }

    pub fn update(&mut self, delta_time: f32) {
        // 发射新粒子
        self.emission_accumulator += delta_time * self.config.emission_rate;
        
        while self.emission_accumulator >= 1.0 && self.active_particles < self.config.max_particles {
            self.emit_particle();
            self.emission_accumulator -= 1.0;
        }

        // 更新现有粒子
        for particle in &mut self.particles {
            if !particle.active {
                continue;
            }

            // 更新年龄
            particle.age += delta_time;

            // 检查生命周期
            if particle.age >= particle.lifetime {
                particle.active = false;
                self.active_particles -= 1;
                continue;
            }

            // 更新物理
            self.update_particle_physics(particle, delta_time);

            // 更新颜色插值
            let t = particle.normalized_age();
            particle.color = Color::lerp(particle.start_color, particle.end_color, t);

            // 更新大小插值
            particle.size = particle.start_size + (particle.end_size - particle.start_size) * t;

            // 更新旋转
            particle.rotation += particle.angular_velocity * delta_time;
        }
    }

    fn emit_particle(&mut self) {
        let mut particle = Particle::new();

        // 设置位置
        particle.position = self.generate_position();

        // 设置速度
        particle.velocity = self.generate_velocity();

        // 设置生命周期
        let (min_lifetime, max_lifetime) = self.config.lifetime;
        particle.lifetime = min_lifetime + (max_lifetime - min_lifetime) * fast_rand();

        // 设置大小
        let (min_size, max_size) = self.config.size;
        particle.start_size = min_size + (max_size - min_size) * fast_rand();
        particle.end_size = particle.start_size * 0.5;
        particle.size = particle.start_size;

        // 设置颜色
        let (start_color, end_color) = self.config.color;
        particle.start_color = start_color;
        particle.end_color = end_color;
        particle.color = start_color;

        // 设置旋转
        let (min_rotation, max_rotation) = self.config.rotation;
        particle.rotation = min_rotation + (max_rotation - min_rotation) * fast_rand();

        // 设置质量
        let (min_mass, max_mass) = self.config.mass;
        particle.mass = min_mass + (max_mass - min_mass) * fast_rand();

        // 设置加速度
        particle.acceleration = self.config.acceleration;

        // 设置角速度
        particle.angular_velocity = (fast_rand() - 0.5) * 100.0;

        // 添加粒子
        let mut added = false;
        for existing in &mut self.particles {
            if !existing.active {
                *existing = particle;
                added = true;
                break;
            }
        }

        if !added && self.particles.len() < self.config.max_particles {
            self.particles.push(particle);
        }

        if !added {
            self.active_particles += 1;
        }
    }

    fn generate_position(&self) -> [f32; 3] {
        match self.config.shape {
            EmitterShape::Point => self.config.position,
            EmitterShape::Line => {
                let t = fast_rand();
                [
                    self.config.position[0] + t * 2.0 - 1.0,
                    self.config.position[1],
                    self.config.position[2],
                ]
            }
            EmitterShape::Circle => {
                let angle = fast_rand() * 2.0 * core::f32::consts::PI;
                let radius = fast_rand().sqrt();
                [
                    self.config.position[0] + angle.cos() * radius,
                    self.config.position[1],
                    self.config.position[2] + angle.sin() * radius,
                ]
            }
            EmitterShape::Rectangle => {
                [
                    self.config.position[0] + (fast_rand() - 0.5) * 2.0,
                    self.config.position[1],
                    self.config.position[2] + (fast_rand() - 0.5) * 2.0,
                ]
            }
            _ => self.config.position,
        }
    }

    fn generate_velocity(&self) -> [f32; 3] {
        let (min_speed, max_speed) = self.config.velocity;
        let speed = min_speed + (max_speed - min_speed) * fast_rand();

        let mut direction = self.config.direction;
        
        // 添加随机扩散
        let spread = self.config.spread;
        direction[0] += (fast_rand() - 0.5) * spread;
        direction[1] += (fast_rand() - 0.5) * spread;
        direction[2] += (fast_rand() - 0.5) * spread;

        // 归一化方向
        let length = (direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]).sqrt();
        if length > 0.0 {
            direction[0] /= length;
            direction[1] /= length;
            direction[2] /= length;
        }

        [
            direction[0] * speed,
            direction[1] * speed,
            direction[2] * speed,
        ]
    }

    fn update_particle_physics(&self, particle: &mut Particle, delta_time: f32) {
        // 更新速度
        particle.velocity[0] += particle.acceleration[0] * delta_time;
        particle.velocity[1] += particle.acceleration[1] * delta_time;
        particle.velocity[2] += particle.acceleration[2] * delta_time;

        // 更新位置
        particle.position[0] += particle.velocity[0] * delta_time;
        particle.position[1] += particle.velocity[1] * delta_time;
        particle.position[2] += particle.velocity[2] * delta_time;
    }

    pub fn set_transform(&mut self, transform: Transform2D) {
        self.transform = transform;
    }

    pub fn set_position(&mut self, position: [f32; 3]) {
        self.config.position = position;
    }

    pub fn set_emission_rate(&mut self, rate: f32) {
        self.config.emission_rate = rate;
    }

    pub fn active_particles(&self) -> usize {
        self.active_particles
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn max_particles(&self) -> usize {
        self.config.max_particles
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn particles(&self) -> &[Particle] {
        &self.particles
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn config(&self) -> &EmitterConfig {
        &self.config
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数

    pub fn config_mut(&mut self) -> &mut EmitterConfig {
        &mut self.config
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅返回结构体成员，无额外逻辑，属于简单的访问器函数
}

/// 粒子系统管理器
pub struct ParticleSystemManager {
    systems: Vec<ParticleSystem>,
}

impl ParticleSystemManager {
    pub fn new() -> Self {
        Self {
            systems: Vec::new(),
        }
    }

    pub fn add_system(&mut self, system: ParticleSystem) -> usize {
        self.systems.push(system);
        self.systems.len() - 1
    }

    pub fn remove_system(&mut self, index: usize) -> Option<ParticleSystem> {
        if index < self.systems.len() {
            Some(self.systems.remove(index))
        } else {
            None
        }
    }

    pub fn get_system(&self, index: usize) -> Option<&ParticleSystem> {
        self.systems.get(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅调用 Vec 的 get 方法，无额外逻辑，属于简单的访问器函数

    pub fn get_system_mut(&mut self, index: usize) -> Option<&mut ParticleSystem> {
        self.systems.get_mut(index)
    } ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+此函数仅调用 Vec 的 get_mut 方法，无额外逻辑，属于简单的访问器函数

    pub fn update(&mut self, delta_time: f32) {
        for system in &mut self.systems {
            system.update(delta_time);
        }
    }
}

/// 快速随机数生成器（简单实现）
fn fast_rand() -> f32 {
    static mut SEED: u32 = 12345;
    unsafe {
        let seed_ptr = &raw mut SEED;
        let new_seed = seed_ptr.read().wrapping_mul(1103515245).wrapping_add(12345);
        core::ptr::write(seed_ptr, new_seed);
        (new_seed & 0x7fffffff) as f32 / 0x7fffffff as f32
    }
}