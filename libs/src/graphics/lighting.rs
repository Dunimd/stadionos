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
use libm::{sqrtf, acosf};
use crate::graphics::color::Color;

/// 光源类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LightType {
    Directional,
    Point,
    Spot,
    Ambient,
}

/// 光照衰减模式
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttenuationMode {
    None,
    Linear,
    Quadratic,
    Custom,
}

/// 基础光源
#[derive(Debug, Clone)]
pub struct Light {
    light_type: LightType,
    position: [f32; 3],
    direction: [f32; 3],
    color: Color,
    intensity: f32,
    range: f32,
    attenuation: [f32; 3], // constant, linear, quadratic
    inner_angle: f32,
    outer_angle: f32,
    cast_shadows: bool,
    enabled: bool,
}

impl Light {
    /// 创建方向光
    pub fn directional(direction: [f32; 3], color: Color, intensity: f32) -> Self {
        let mut direction = direction;
        let length = sqrtf(direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]);
        if length > 0.0 {
            direction[0] /= length;
            direction[1] /= length;
            direction[2] /= length;
        }

        Self {
            light_type: LightType::Directional,
            position: [0.0, 0.0, 0.0],
            direction,
            color,
            intensity,
            range: f32::MAX,
            attenuation: [1.0, 0.0, 0.0],
            inner_angle: 0.0,
            outer_angle: 0.0,
            cast_shadows: true,
            enabled: true,
        }
    }

    /// 创建点光源
    pub fn point(position: [f32; 3], color: Color, intensity: f32, range: f32) -> Self {
        Self {
            light_type: LightType::Point,
            position,
            direction: [0.0, 0.0, 0.0],
            color,
            intensity,
            range,
            attenuation: [1.0, 0.09, 0.032], // 标准衰减系数
            inner_angle: 0.0,
            outer_angle: 0.0,
            cast_shadows: true,
            enabled: true,
        }
    }

    /// 创建聚光灯
    pub fn spot(
        position: [f32; 3],
        direction: [f32; 3],
        color: Color,
        intensity: f32,
        range: f32,
        inner_angle: f32,
        outer_angle: f32,
    ) -> Self {
        let mut direction = direction;
        let length = sqrtf(direction[0] * direction[0] + direction[1] * direction[1] + direction[2] * direction[2]);
        if length > 0.0 {
            direction[0] /= length;
            direction[1] /= length;
            direction[2] /= length;
        }

        Self {
            light_type: LightType::Spot,
            position,
            direction,
            color,
            intensity,
            range,
            attenuation: [1.0, 0.09, 0.032],
            inner_angle: inner_angle.to_radians(),
            outer_angle: outer_angle.to_radians(),
            cast_shadows: true,
            enabled: true,
        }
    }

    /// 创建环境光
    pub fn ambient(color: Color, intensity: f32) -> Self {
        Self {
            light_type: LightType::Ambient,
            position: [0.0, 0.0, 0.0],
            direction: [0.0, 0.0, 0.0],
            color,
            intensity,
            range: f32::MAX,
            attenuation: [1.0, 0.0, 0.0],
            inner_angle: 0.0,
            outer_angle: 0.0,
            cast_shadows: false,
            enabled: true,
        }
    }

    /// 计算光照衰减
    pub fn calculate_attenuation(&self, distance: f32) -> f32 {
        if self.light_type == LightType::Directional || self.light_type == LightType::Ambient {
            return 1.0;
        }

        let distance = distance.min(self.range);
        let denom = self.attenuation[0] + self.attenuation[1] * distance + self.attenuation[2] * distance * distance;
        1.0 / denom.max(1.0)
    }

    /// 计算聚光灯强度
    pub fn calculate_spot_intensity(&self, light_dir: [f32; 3]) -> f32 {
        if self.light_type != LightType::Spot {
            return 1.0;
        }

        let dot = light_dir[0] * self.direction[0] + light_dir[1] * self.direction[1] + light_dir[2] * self.direction[2];
        let angle = acosf(dot);

        if angle <= self.inner_angle {
            1.0
        } else if angle >= self.outer_angle {
            0.0
        } else {
            let factor = (angle - self.inner_angle) / (self.outer_angle - self.inner_angle);
            1.0 - factor
        }
    }

    pub fn light_type(&self) -> LightType {
        self.light_type
    }

    pub fn position(&self) -> [f32; 3] {
        self.position
    }

    pub fn direction(&self) -> [f32; 3] {
        self.direction
    }

    pub fn color(&self) -> Color {
        self.color
    }

    pub fn intensity(&self) -> f32 {
        self.intensity
    }

    pub fn range(&self) -> f32 {
        self.range
    }

    pub fn set_position(&mut self, position: [f32; 3]) {
        self.position = position;
    }

    pub fn set_direction(&mut self, direction: [f32; 3]) {
        self.direction = direction;
    }

    pub fn set_color(&mut self, color: Color) {
        self.color = color;
    }

    pub fn set_intensity(&mut self, intensity: f32) {
        self.intensity = intensity;
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }
}

/// 材质属性
#[derive(Debug, Clone)]
pub struct Material {
    base_color: Color,
    metallic: f32,
    roughness: f32,
    emissive: Color,
    opacity: f32,
    reflectance: f32,
}

impl Default for Material {
    fn default() -> Self {
        Self {
            base_color: Color::rgb(0.8, 0.8, 0.8),
            metallic: 0.0,
            roughness: 0.5,
            emissive: Color::rgb(0.0, 0.0, 0.0),
            opacity: 1.0,
            reflectance: 0.5,
        }
    }
}

impl Material {
    pub fn new(base_color: Color) -> Self {
        Self {
            base_color,
            ..Default::default()
        }
    }

    pub fn base_color(&self) -> Color {
        self.base_color
    }

    pub fn set_base_color(&mut self, color: Color) {
        self.base_color = color;
    }

    pub fn metallic(&self) -> f32 {
        self.metallic
    }

    pub fn set_metallic(&mut self, metallic: f32) {
        self.metallic = metallic.clamp(0.0, 1.0);
    }

    pub fn roughness(&self) -> f32 {
        self.roughness
    }

    pub fn set_roughness(&mut self, roughness: f32) {
        self.roughness = roughness.clamp(0.0, 1.0);
    }

    pub fn emissive(&self) -> Color {
        self.emissive
    }

    pub fn set_emissive(&mut self, emissive: Color) {
        self.emissive = emissive;
    }

    pub fn opacity(&self) -> f32 {
        self.opacity
    }

    pub fn set_opacity(&mut self, opacity: f32) {
        self.opacity = opacity.clamp(0.0, 1.0);
    }

    pub fn reflectance(&self) -> f32 {
        self.reflectance
    }

    pub fn set_reflectance(&mut self, reflectance: f32) {
        self.reflectance = reflectance.clamp(0.0, 1.0);
    }
}

/// 光照场景
pub struct LightingScene {
    lights: Vec<Light>,
    ambient_light: Light,
    shadow_enabled: bool,
}

impl LightingScene {
    pub fn new() -> Self {
        Self {
            lights: Vec::new(),
            ambient_light: Light::ambient(Color::rgb(0.2, 0.2, 0.2), 1.0),
            shadow_enabled: true,
        }
    }

    pub fn add_light(&mut self, light: Light) -> usize {
        self.lights.push(light);
        self.lights.len() - 1
    }

    pub fn remove_light(&mut self, index: usize) -> Option<Light> {
        if index < self.lights.len() {
            Some(self.lights.remove(index))
        } else {
            None
        }
    }

    pub fn get_light(&self, index: usize) -> Option<&Light> {
        self.lights.get(index)
    }

    pub fn get_light_mut(&mut self, index: usize) -> Option<&mut Light> {
        self.lights.get_mut(index)
    }

    pub fn ambient_light(&self) -> &Light {
        &self.ambient_light
    }

    pub fn ambient_light_mut(&mut self) -> &mut Light {
        &mut self.ambient_light
    }

    pub fn set_ambient_light(&mut self, light: Light) {
        self.ambient_light = light;
    }

    pub fn lights(&self) -> &[Light] {
        &self.lights
    }

    pub fn lights_mut(&mut self) -> &mut [Light] {
        &mut self.lights
    }

    pub fn enable_shadows(&mut self, enabled: bool) {
        self.shadow_enabled = enabled;
    }

    pub fn shadows_enabled(&self) -> bool {
        self.shadow_enabled
    }

    /// 计算顶点光照
    pub fn calculate_vertex_lighting(
        &self,
        position: [f32; 3],
        normal: [f32; 3],
        material: &Material,
    ) -> Color {
        let mut final_color = Color::rgb(0.0, 0.0, 0.0);

        // 添加环境光
        let ambient = self.ambient_light.color() * self.ambient_light.intensity();
        final_color = final_color + ambient * material.base_color();

        // 计算每个光源的贡献
        for light in &self.lights {
            if !light.is_enabled() {
                continue;
            }

            let light_color = light.color() * light.intensity();
            let mut light_contribution = Color::rgb(0.0, 0.0, 0.0);

            match light.light_type() {
                LightType::Directional => {
                    let light_dir = light.direction();
                    let dot = normal[0] * light_dir[0] + normal[1] * light_dir[1] + normal[2] * light_dir[2];
                    let diffuse = dot.max(0.0);
                    light_contribution = light_color * diffuse;
                }
                LightType::Point => {
                    let light_pos = light.position();
                    let mut light_dir = [
                        light_pos[0] - position[0],
                        light_pos[1] - position[1],
                        light_pos[2] - position[2],
                    ];
                    
                    let distance = sqrtf(light_dir[0] * light_dir[0] + light_dir[1] * light_dir[1] + light_dir[2] * light_dir[2]);
                    if distance > 0.0 {
                        light_dir[0] /= distance;
                        light_dir[1] /= distance;
                        light_dir[2] /= distance;
                    }

                    let dot = normal[0] * light_dir[0] + normal[1] * light_dir[1] + normal[2] * light_dir[2];
                    let diffuse = dot.max(0.0);
                    let attenuation = light.calculate_attenuation(distance);
                    light_contribution = light_color * diffuse * attenuation;
                }
                LightType::Spot => {
                    let light_pos = light.position();
                    let mut light_dir = [
                        light_pos[0] - position[0],
                        light_pos[1] - position[1],
                        light_pos[2] - position[2],
                    ];
                    
                    let distance = sqrtf(light_dir[0] * light_dir[0] + light_dir[1] * light_dir[1] + light_dir[2] * light_dir[2]);
                    if distance > 0.0 {
                        light_dir[0] /= distance;
                        light_dir[1] /= distance;
                        light_dir[2] /= distance;
                    }

                    let dot = normal[0] * light_dir[0] + normal[1] * light_dir[1] + normal[2] * light_dir[2];
                    let diffuse = dot.max(0.0);
                    let attenuation = light.calculate_attenuation(distance);
                    let spot_intensity = light.calculate_spot_intensity(light_dir);
                    light_contribution = light_color * diffuse * attenuation * spot_intensity;
                }
                LightType::Ambient => {
                    ///!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!!+空壳函数，仅包含注释，无实际逻辑
                    // 已在上面处理
                }
            }

            final_color = final_color + light_contribution * material.base_color();
        }

        // 添加自发光
        final_color = final_color + material.emissive();

        // 应用透明度
        final_color = final_color * material.opacity();

        final_color
    }
}