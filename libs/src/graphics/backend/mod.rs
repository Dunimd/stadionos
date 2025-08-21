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

pub mod wayland;
pub mod wlroots;
pub mod common;

use alloc::boxed::Box;
use crate::graphics::GraphicsError;
use crate::graphics::renderer::RendererBackend;

/// 图形后端类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphicsBackend {
    /// Wayland原生后端
    Wayland,
    /// wlroots扩展后端
    Wlroots,
    /// 软件渲染后端
    Software,
}

/// 后端创建参数
#[derive(Debug, Clone)]
pub struct BackendConfig {
    pub width: u32,
    pub height: u32,
    pub title: &'static str,
    pub fullscreen: bool,
    pub vsync: bool,
    pub backend: GraphicsBackend,
}

impl Default for BackendConfig {
    fn default() -> Self {
        Self {
            width: 800,
            height: 600,
            title: "StadionOS Application",
            fullscreen: false,
            vsync: true,
            backend: GraphicsBackend::Wayland,
        }
    }
}

/// 统一的图形上下文
pub struct GraphicsContext {
    backend: GraphicsBackend,
    renderer: Box<dyn RendererBackend>,
    width: u32,
    height: u32,
}

impl GraphicsContext {
    /// 创建新的图形上下文
    pub fn new(config: BackendConfig) -> Result<Self, GraphicsError> {
        let (backend, renderer) = match config.backend {
            GraphicsBackend::Wayland => {
                let renderer = wayland::WaylandRenderer::new(config.clone())?;
                (GraphicsBackend::Wayland, Box::new(renderer) as Box<dyn RendererBackend>)
            }
            GraphicsBackend::Wlroots => {
                let renderer = wlroots::WlrootsRenderer::new(config.clone())?;
                (GraphicsBackend::Wlroots, Box::new(renderer) as Box<dyn RendererBackend>)
            }
            GraphicsBackend::Software => {
                let renderer = common::SoftwareRenderer::new(config.clone())?;
                (GraphicsBackend::Software, Box::new(renderer) as Box<dyn RendererBackend>)
            }
        };

        Ok(Self {
            backend,
            renderer,
            width: config.width,
            height: config.height,
        })
    }

    /// 获取当前后端类型
    pub fn backend(&self) -> GraphicsBackend {
        self.backend
    }

    /// 获取渲染器
    pub fn renderer(&mut self) -> &mut dyn RendererBackend {
        &mut *self.renderer
    }

    /// 调整大小
    pub fn resize(&mut self, width: u32, height: u32) {
        self.width = width;
        self.height = height;
        self.renderer.resize(width, height);
    }

    /// 获取尺寸
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
}