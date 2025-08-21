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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioFormat {
    S8 = 0,     // 8位有符号整数
    U8 = 1,     // 8位无符号整数
    S16 = 2,    // 16位有符号整数
    U16 = 3,    // 16位无符号整数
    S32 = 4,    // 32位有符号整数
    U32 = 5,    // 32位无符号整数
    F32 = 6,    // 32位浮点数
    F64 = 7,    // 64位浮点数
}

impl AudioFormat {
    pub fn bytes_per_sample(&self) -> usize {
        match self {
            AudioFormat::S8 | AudioFormat::U8 => 1,
            AudioFormat::S16 | AudioFormat::U16 => 2,
            AudioFormat::S32 | AudioFormat::U32 | AudioFormat::F32 => 4,
            AudioFormat::F64 => 8,
        }
    }

    pub fn is_float(&self) -> bool {
        matches!(self, AudioFormat::F32 | AudioFormat::F64)
    }
}

/// 音频通道布局
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum ChannelLayout {
    Mono = 1,
    Stereo = 2,
    Quad = 4,
    Surround51 = 6,
    Surround71 = 8,
}

impl ChannelLayout {
    pub fn channel_count(&self) -> usize {
        *self as usize
    }
}

/// 音频采样参数
#[derive(Debug, Clone, Copy)]
pub struct AudioSpec {
    pub format: AudioFormat,
    pub channels: ChannelLayout,
    pub sample_rate: u32,
    pub buffer_size: usize,
}

impl AudioSpec {
    pub const fn new(format: AudioFormat, channels: ChannelLayout, 
                     sample_rate: u32, buffer_size: usize) -> Self {
        AudioSpec {
            format,
            channels,
            sample_rate,
            buffer_size,
        }
    }

    pub fn bytes_per_second(&self) -> usize {
        self.sample_rate as usize * 
        self.channels.channel_count() * 
        self.format.bytes_per_sample()
    }

    pub fn frame_size(&self) -> usize {
        self.channels.channel_count() * self.format.bytes_per_sample()
    }
}

/// 音频设备状态
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioDeviceState {
    Stopped = 0,
    Playing = 1,
    Paused = 2,
    Recording = 3,
    Error = 4,
}

/// 音频设备类型
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u32)]
pub enum AudioDeviceType {
    Output = 0,
    Input = 1,
    Duplex = 2,
}

/// 音频缓冲区
pub struct AudioBuffer {
    pub data: Vec<u8>,
    pub format: AudioFormat,
    pub channels: ChannelLayout,
    pub sample_rate: u32,
    pub position: usize,
    pub length: usize,
}

impl AudioBuffer {
    pub fn new(spec: AudioSpec, length: usize) -> Self {
        let data_size = length * spec.frame_size();
        AudioBuffer {
            data: vec![0; data_size],
            format: spec.format,
            channels: spec.channels,
            sample_rate: spec.sample_rate,
            position: 0,
            length,
        }
    }

    pub fn write_samples(&mut self, samples: &[f32]) -> usize {
        let frame_size = self.frame_size();
        let max_samples = (self.data.len() - self.position) / frame_size;
        let samples_to_write = samples.len().min(max_samples);

        match self.format {
            AudioFormat::F32 => {
                let ptr = unsafe { 
                    self.data.as_mut_ptr().add(self.position) as *mut f32 
                };
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        samples.as_ptr(), 
                        ptr, 
                        samples_to_write
                    );
                }
            }
            AudioFormat::S16 => {
                let ptr = unsafe { 
                    self.data.as_mut_ptr().add(self.position) as *mut i16 
                };
                for (i, &sample) in samples.iter().enumerate() {
                    let converted = (sample * 32767.0) as i16;
                    unsafe { *ptr.add(i) = converted };
                }
            }
            _ => return 0,
        }

        self.position += samples_to_write * frame_size;
        samples_to_write
    }

    pub fn read_samples(&mut self, samples: &mut [f32]) -> usize {
        let frame_size = self.frame_size();
        let max_samples = (self.data.len() - self.position) / frame_size;
        let samples_to_read = samples.len().min(max_samples);

        match self.format {
            AudioFormat::F32 => {
                let ptr = unsafe { 
                    self.data.as_ptr().add(self.position) as *const f32 
                };
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        ptr, 
                        samples.as_mut_ptr(), 
                        samples_to_read
                    );
                }
            }
            AudioFormat::S16 => {
                let ptr = unsafe { 
                    self.data.as_ptr().add(self.position) as *const i16 
                };
                for (i, sample) in samples.iter_mut().enumerate() {
                    let raw = unsafe { *ptr.add(i) };
                    *sample = raw as f32 / 32767.0;
                }
            }
            _ => return 0,
        }

        self.position += samples_to_read * frame_size;
        samples_to_read
    }

    pub fn frame_size(&self) -> usize {
        self.channels.channel_count() * self.format.bytes_per_sample()
    }

    pub fn reset(&mut self) {
        self.position = 0;
    }

    pub fn is_full(&self) -> bool {
        self.position >= self.data.len()
    }

    pub fn is_empty(&self) -> bool {
        self.position == 0
    }
}

/// 音频设备
pub struct AudioDevice {
    pub device_type: AudioDeviceType,
    pub spec: AudioSpec,
    pub state: AudioDeviceState,
    pub buffer: AudioBuffer,
    pub volume: f32,
    pub muted: bool,
}

impl AudioDevice {
    pub fn new(device_type: AudioDeviceType, spec: AudioSpec) -> Result<Self, i32> {
        let buffer = AudioBuffer::new(spec, spec.buffer_size);
        
        Ok(AudioDevice {
            device_type,
            spec,
            state: AudioDeviceState::Stopped,
            buffer,
            volume: 1.0,
            muted: false,
        })
    }

    pub fn start(&mut self) -> Result<(), i32> {
        if self.state == AudioDeviceState::Error {
            return Err(-1);
        }

        self.state = match self.device_type {
            AudioDeviceType::Output => AudioDeviceState::Playing,
            AudioDeviceType::Input => AudioDeviceState::Recording,
            AudioDeviceType::Duplex => AudioDeviceState::Playing,
        };

        Ok(())
    }

    pub fn stop(&mut self) -> Result<(), i32> {
        self.state = AudioDeviceState::Stopped;
        Ok(())
    }

    pub fn pause(&mut self) -> Result<(), i32> {
        self.state = AudioDeviceState::Paused;
        Ok(())
    }

    pub fn resume(&mut self) -> Result<(), i32> {
        self.state = match self.device_type {
            AudioDeviceType::Output => AudioDeviceState::Playing,
            AudioDeviceType::Input => AudioDeviceState::Recording,
            AudioDeviceType::Duplex => AudioDeviceState::Playing,
        };
        Ok(())
    }

    pub fn set_volume(&mut self, volume: f32) -> Result<(), i32> {
        if volume < 0.0 || volume > 1.0 {
            return Err(-1);
        }
        self.volume = volume;
        Ok(())
    }

    pub fn get_volume(&self) -> f32 {
        self.volume
    }

    pub fn mute(&mut self) {
        self.muted = true;
    }

    pub fn unmute(&mut self) {
        self.muted = false;
    }

    pub fn is_muted(&self) -> bool {
        self.muted
    }

    pub fn write_audio(&mut self, data: &[u8]) -> Result<usize, i32> {
        if self.device_type != AudioDeviceType::Output && 
           self.device_type != AudioDeviceType::Duplex {
            return Err(-1);
        }

        if self.state != AudioDeviceState::Playing {
            return Err(-1);
        }

        let frame_size = self.spec.frame_size();
        let frames = data.len() / frame_size;
        let max_frames = self.buffer.data.len() / frame_size;

        if frames > max_frames {
            return Err(-1);
        }

        self.buffer.data[..data.len()].copy_from_slice(data);
        self.buffer.position = 0;

        Ok(data.len())
    }

    pub fn read_audio(&mut self, buffer: &mut [u8]) -> Result<usize, i32> {
        if self.device_type != AudioDeviceType::Input && 
           self.device_type != AudioDeviceType::Duplex {
            return Err(-1);
        }

        if self.state != AudioDeviceState::Recording {
            return Err(-1);
        }

        let available = self.buffer.data.len() - self.buffer.position;
        let to_read = buffer.len().min(available);

        buffer[..to_read].copy_from_slice(&self.buffer.data[self.buffer.position..self.buffer.position + to_read]);
        self.buffer.position += to_read;

        Ok(to_read)
    }
}

/// 音频混音器
pub struct AudioMixer {
    pub sample_rate: u32,
    pub channels: ChannelLayout,
    pub buffer: Vec<f32>,
    pub sources: Vec<AudioSource>,
}

impl AudioMixer {
    pub fn new(sample_rate: u32, channels: ChannelLayout) -> Self {
        AudioMixer {
            sample_rate,
            channels,
            buffer: Vec::new(),
            sources: Vec::new(),
        }
    }

    pub fn add_source(&mut self, source: AudioSource) -> usize {
        self.sources.push(source);
        self.sources.len() - 1
    }

    pub fn remove_source(&mut self, index: usize) -> bool {
        if index < self.sources.len() {
            self.sources.remove(index);
            true
        } else {
            false
        }
    }

    pub fn mix(&mut self, frames: usize) -> &[f32] {
        let channel_count = self.channels.channel_count();
        let buffer_size = frames * channel_count;
        
        self.buffer.resize(buffer_size, 0.0);
        
        for source in &mut self.sources {
            if source.playing {
                let mut temp_buffer = vec![0.0; buffer_size];
                let samples_read = source.get_samples(&mut temp_buffer);
                
                if samples_read > 0 {
                    let volume = source.volume;
                    for (i, &sample) in temp_buffer.iter().enumerate() {
                        if i < self.buffer.len() {
                            self.buffer[i] += sample * volume;
                        }
                    }
                }
            }
        }

        // 限制输出范围
        for sample in &mut self.buffer {
            *sample = sample.clamp(-1.0, 1.0);
        }

        &self.buffer
    }
}

/// 音频源
pub struct AudioSource {
    pub data: Vec<f32>,
    pub position: usize,
    pub volume: f32,
    pub playing: bool,
    pub loop_mode: bool,
}

impl AudioSource {
    pub fn new(data: Vec<f32>) -> Self {
        AudioSource {
            data,
            position: 0,
            volume: 1.0,
            playing: false,
            loop_mode: false,
        }
    }

    pub fn play(&mut self) {
        self.playing = true;
    }

    pub fn pause(&mut self) {
        self.playing = false;
    }

    pub fn stop(&mut self) {
        self.playing = false;
        self.position = 0;
    }

    pub fn get_samples(&mut self, buffer: &mut [f32]) -> usize {
        if !self.playing {
            return 0;
        }

        let available = self.data.len() - self.position;
        let to_read = buffer.len().min(available);

        if to_read > 0 {
            buffer[..to_read].copy_from_slice(&self.data[self.position..self.position + to_read]);
            self.position += to_read;

            if self.position >= self.data.len() {
                if self.loop_mode {
                    self.position = 0;
                } else {
                    self.playing = false;
                    self.position = 0;
                }
            }
        }

        to_read
    }

    pub fn set_volume(&mut self, volume: f32) {
        self.volume = volume.clamp(0.0, 1.0);
    }

    pub fn set_loop(&mut self, loop_mode: bool) {
        self.loop_mode = loop_mode;
    }
}

/// 音频管理器
pub struct AudioManager {
    pub devices: Vec<AudioDevice>,
    pub mixer: AudioMixer,
    pub active_device: Option<usize>,
}

impl AudioManager {
    pub fn new() -> Self {
        AudioManager {
            devices: Vec::new(),
            mixer: AudioMixer::new(44100, ChannelLayout::Stereo),
            active_device: None,
        }
    }

    pub fn add_device(&mut self, device: AudioDevice) -> usize {
        self.devices.push(device);
        self.devices.len() - 1
    }

    pub fn get_device(&self, index: usize) -> Option<&AudioDevice> {
        self.devices.get(index)
    }

    pub fn get_device_mut(&mut self, index: usize) -> Option<&mut AudioDevice> {
        self.devices.get_mut(index)
    }

    pub fn set_active_device(&mut self, index: usize) -> bool {
        if index < self.devices.len() {
            self.active_device = Some(index);
            true
        } else {
            false
        }
    }

    pub fn get_active_device(&self) -> Option<&AudioDevice> {
        self.active_device.map(|idx| &self.devices[idx])
    }

    pub fn get_active_device_mut(&mut self) -> Option<&mut AudioDevice> {
        self.active_device.map(|idx| &mut self.devices[idx])
    }

    pub fn play_audio(&mut self, data: &[u8], _format: AudioFormat, 
                      _channels: ChannelLayout, _sample_rate: u32) -> Result<(), i32> {
        if let Some(device) = self.get_active_device_mut() {
            device.write_audio(data)?;
            device.start()
        } else {
            Err(-1)
        }
    }

    pub fn stop_audio(&mut self) -> Result<(), i32> {
        if let Some(device) = self.get_active_device_mut() {
            device.stop()
        } else {
            Err(-1)
        }
    }

    pub fn set_volume(&mut self, volume: f32) -> Result<(), i32> {
        if let Some(device) = self.get_active_device_mut() {
            device.set_volume(volume)
        } else {
            Err(-1)
        }
    }
}

// 全局音频管理器
static mut AUDIO_MANAGER: Option<AudioManager> = None;

pub fn init_audio() -> Result<(), i32> {
    unsafe {
        AUDIO_MANAGER = Some(AudioManager::new());
    }
    Ok(())
}

pub fn get_audio_manager() -> Option<&'static mut AudioManager> {
    unsafe { core::ptr::addr_of_mut!(AUDIO_MANAGER).as_mut().and_then(|m| m.as_mut()) }
}

// C兼容的音频API
#[no_mangle]
pub extern "C" fn stadion_audio_init() -> i32 {
    if init_audio().is_ok() {
        0
    } else {
        -1
    }
}

#[no_mangle]
pub extern "C" fn stadion_audio_play(data: *const u8, length: usize, 
                                     format: u32, channels: u32, sample_rate: u32) -> i32 {
    if data.is_null() || length == 0 {
        return -1;
    }

    let audio_format = match format {
        0 => AudioFormat::S8,
        1 => AudioFormat::U8,
        2 => AudioFormat::S16,
        3 => AudioFormat::U16,
        4 => AudioFormat::S32,
        5 => AudioFormat::U32,
        6 => AudioFormat::F32,
        7 => AudioFormat::F64,
        _ => return -1,
    };

    let channel_layout = match channels {
        1 => ChannelLayout::Mono,
        2 => ChannelLayout::Stereo,
        4 => ChannelLayout::Quad,
        6 => ChannelLayout::Surround51,
        8 => ChannelLayout::Surround71,
        _ => return -1,
    };

    let slice = unsafe { core::slice::from_raw_parts(data, length) };
    
    if let Some(manager) = get_audio_manager() {
        if manager.play_audio(slice, audio_format, channel_layout, sample_rate).is_ok() {
            return 0;
        }
    }
    
    -1
}

#[no_mangle]
pub extern "C" fn stadion_audio_stop() -> i32 {
    if let Some(manager) = get_audio_manager() {
        if manager.stop_audio().is_ok() {
            return 0;
        }
    }
    -1
}

#[no_mangle]
pub extern "C" fn stadion_audio_set_volume(volume: f32) -> i32 {
    if let Some(manager) = get_audio_manager() {
        if manager.set_volume(volume).is_ok() {
            return 0;
        }
    }
    -1
}

#[no_mangle]
pub extern "C" fn stadion_audio_get_volume(volume: *mut f32) -> i32 {
    if volume.is_null() {
        return -1;
    }

    if let Some(manager) = get_audio_manager() {
        if let Some(device) = manager.get_active_device() {
            unsafe {
                *volume = device.get_volume();
            }
            return 0;
        }
    }
    -1
}
use alloc::vec::Vec;
use alloc::vec;