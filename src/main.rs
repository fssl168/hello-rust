// 添加必要的导入声明
use eframe::{App, Frame, Error};
use egui::{Context, CentralPanel, Color32};

// 冒泡排序函数实现
fn bubble_sort(arr: &mut [i32]) {
    let n = arr.len();
    let mut swapped = true;
    let mut pass = 0;

    // 外层循环：当没有交换发生时说明数组已排序，可提前退出
    while swapped {
        swapped = false;
        // 内层循环：每轮将最大元素"冒泡"到未排序部分的末尾
        // 优化：每完成一轮，未排序部分长度减1（pass计数）
        for i in 0..n - pass - 1 {
            if arr[i] > arr[i + 1] {
                // 交换相邻元素
                arr.swap(i, i + 1);
                swapped = true;
            }
        }
        pass += 1;
    }
}

// 新增：GUI应用状态
struct SortApp {
    input: String,          // 用户输入的数字字符串
    original_array: Vec<i32>, // 原始数组
    sorted_array: Vec<i32>,   // 排序后数组
    error_message: String,   // 错误提示
}

impl Default for SortApp {
    fn default() -> Self {
        // 默认输入字符串
        let default_input = "64, 34, 25, 12, 22, 11, 90".to_string();

        // 解析默认输入为数组（因默认输入已知有效，使用unwrap安全）
        let original_array = default_input
            .split(',')
            .map(|s| s.trim())
            .map(|s| s.parse::<i32>().unwrap())
            .collect::<Vec<_>>();

        // 预排序默认数组
        let mut sorted_array = original_array.clone();
        bubble_sort(&mut sorted_array);

        Self {
            input: default_input,
            original_array,
            sorted_array,
            error_message: String::new(),
        }
    }
}

// 实现eframe应用接口 - 修改导入路径使用已导入的别名
impl App for SortApp {
    fn update(&mut self, ctx: &Context, _frame: &mut Frame) {
        CentralPanel::default().show(ctx, |ui| {
            ui.heading("冒泡排序可视化工具");
            ui.separator();

            // 输入区域
            ui.label("请输入数字（用逗号分隔）:");
            ui.text_edit_multiline(&mut self.input);

            // 排序按钮
            if ui.button("执行排序").clicked() {
                self.error_message.clear();
                
                // 将中文逗号转换为英文逗号
                let normalized_input = self.input.replace('，', ",");
                
                // 解析输入为数组
                self.original_array = normalized_input
                    .split(',')
                    .map(|s| s.trim())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse())
                    .collect::<Result<Vec<i32>, _>>()
                    .unwrap_or_else(|e| {
                        self.error_message = format!("输入错误: {}", e);
                        Vec::new()
                    });

                // 执行排序
                if !self.original_array.is_empty() {
                    self.sorted_array = self.original_array.clone();
                    bubble_sort(&mut self.sorted_array);
                }
            }

            // 显示错误信息 - 修改Color32使用已导入的别名
            if !self.error_message.is_empty() {
                ui.colored_label(Color32::RED, &self.error_message);
            }

            // 显示结果
            if !self.original_array.is_empty() {
                ui.separator();
                ui.label(format!("原始数组: {:?}", self.original_array));
                ui.label(format!("排序后: {:?}", self.sorted_array));
            }
        });
    }
}

// 新增：GUI主函数 - 保持不变
fn main() -> Result<(), Error> {
    // 创建字体定义
    let mut fonts = egui::FontDefinitions::default();
    
    // 根据不同操作系统加载中文字体
    #[cfg(target_os = "windows")]
    {
        // Windows系统：尝试加载微软雅黑字体
        if let Ok(font_data) = std::fs::read("C:\\Windows\\Fonts\\msyh.ttc") {
            // 添加字体到默认字体族
            fonts.font_data.insert(
                "msyh".to_owned(),
                egui::FontData::from_owned(font_data),
            );
            fonts.families.get_mut(&egui::FontFamily::Proportional)
                .unwrap()
                .insert(0, "msyh".to_owned());
        }
    }
    
    #[cfg(target_os = "linux")]
    {
        // Linux系统：尝试加载常见的中文字体
        let font_paths = [
            "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
            "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
            "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        ];
        
        for font_path in &font_paths {
            if let Ok(font_data) = std::fs::read(font_path) {
                let font_name = match font_path {
                    p if p.contains("DejaVu") => "dejavu",
                    p if p.contains("Liberation") => "liberation",
                    p if p.contains("Noto") => "noto",
                    p if p.contains("wqy") => "wqy",
                    _ => "default",
                };
                
                fonts.font_data.insert(
                    font_name.to_owned(),
                    egui::FontData::from_owned(font_data),
                );
                fonts.families.get_mut(&egui::FontFamily::Proportional)
                    .unwrap()
                    .insert(0, font_name.to_owned());
                break; // 找到第一个可用字体就退出
            }
        }
    }
    
    let options = eframe::NativeOptions {
        initial_window_size: Some(egui::vec2(400.0, 300.0)),
        ..Default::default()
    };
    
    eframe::run_native(
        "冒泡排序工具",
        options,
        Box::new(|cc| {
            // 设置字体
            cc.egui_ctx.set_fonts(fonts);
            Box::new(SortApp::default())
        }),
    )
}