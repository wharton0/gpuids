// 1. 导入 io 模块和 Write trait
use std::io::{self, Write};
use colored::*;

// 3. 定义结构体 (保持不变)
#[derive(Debug, Clone, Copy)]
struct GpuMapping {
    minor_number: &'static str,
    bus_id: &'static str,
    module_id: &'static str,
    slot: &'static str,
    psb: &'static str,
}

// 4. 静态数据 (保持不变)
const DATA: [GpuMapping; 8] = [
    GpuMapping { minor_number: "0", bus_id: "19", module_id: "gpu2", slot: "s28", psb: "psb1" },
    GpuMapping { minor_number: "1", bus_id: "3B", module_id: "gpu4", slot: "s24", psb: "psb1" },
    GpuMapping { minor_number: "2", bus_id: "4C", module_id: "gpu1", slot: "s23", psb: "psb2" },
    GpuMapping { minor_number: "3", bus_id: "5D", module_id: "gpu3", slot: "s27", psb: "psb2" },
    GpuMapping { minor_number: "4", bus_id: "9B", module_id: "gpu7", slot: "s25", psb: "psb3" },
    GpuMapping { minor_number: "5", bus_id: "BB", module_id: "gpu5", slot: "s21", psb: "psb3" },
    GpuMapping { minor_number: "6", bus_id: "CB", module_id: "gpu6", slot: "s26", psb: "psb4" },
    GpuMapping { minor_number: "7", bus_id: "DB", module_id: "gpu8", slot: "s22", psb: "psb4" },
];

// 5. 为结构体实现的方法 (已更新颜色代码)
impl GpuMapping {
    fn check_and_print(&self, input: &str) -> bool {
        
        let fields = [
            ("Minor Number", self.minor_number),
            ("Bus ID", self.bus_id),
            ("Module ID", self.module_id),
            ("slot", self.slot),
            ("PSB", self.psb),
        ];

        let matched_field_index = fields.iter()
            .position(|&(_, value)| input.eq_ignore_ascii_case(value));
        
        let Some(matched_index) = matched_field_index else {
            return false;
        };
        
        // 遍历所有字段，只打印索引不等于匹配索引的项
        for (index, (label, value)) in fields.iter().enumerate() {
            if index != matched_index {
                // --- 关键改动：使用 colored crate ---
                println!("{}: {}", label, value.green()); 
            }
        }
        
        true
    }
}

// 6. 主函数 (保持不变)
fn main() {
    // 检查命令行参数
    let args: Vec<String> = std::env::args().collect();
    if args.iter().any(|arg| arg == "-nc") {
        colored::control::set_override(false);
    } else {
        // 仅在未禁用颜色时尝试启用 Windows ANSI 支持
        let _ = enable_ansi_support::enable_ansi_support();
    }

    println!("=== GPU 映射查询程序 -Wharton Wang v1.0 ===");
    println!("  (提示: 使用参数 '-nc' 可禁用颜色输出)");
    println!("  本程序用于查询操作系统ID与物理GPU位置的对应关系。");
    
    println!("\n字段说明:");
    println!("  * Minor Number: 操作系统内的设备ID (例如: 0, 1, 2...)");
    println!("  * Module ID:    GPU模块的物理ID (例如: gpu1, gpu2...)");
    println!("  * slot:         GPU所在的物理槽位 (例如: s21, s22...)");
    println!("  * Bus ID (Hex): GPU的PCIe总线地址 (例如: 19, 3B...)");
    println!("  * PSB:          所属的PSB板 (例如: psb1, psb2...)");

    println!("\n使用说明:");
    println!("  您可以输入上述任意字段中的一个值（不区分大小写），");
    println!("  程序将返回该行所有其他字段的值。");
    
    // 注意：这里的示例输出不会显示颜色，颜色只在终端运行时生效
    println!("\n  例如，输入 '1' (Minor Number)，将返回：");
    println!("    Bus ID: 3B");
    println!("    Module ID: gpu4");
    println!("    slot: s24");
    println!("    PSB: psb1");
    
    println!("\n  又例如，输入 'gpu1' (Module ID)，将返回：");
    println!("    Minor Number: 2");
    println!("    Bus ID: 4C");
    println!("    slot: s23");
    println!("    PSB: psb2");
    println!("    ---");

    println!("\n  输入 'q' 退出程序。");
    println!("\n-------------------------------------------------"); 
    
    println!("数据已加载。总共 {} 条记录。", DATA.len());

    // 循环读取用户输入
    loop {
        print!("\n请输入任意一个值 (或输入 'q' 退出): "); 
        io::stdout().flush().expect("无法刷新标准输出"); 

        let mut input = String::new();
        io::stdin()
            .read_line(&mut input)
            .expect("无法读取行");

        let input = input.trim();

        if input.eq_ignore_ascii_case("q") {
            println!("再见！");
            break;
        }

        if input.is_empty() {
            continue;
        }

        let mut found = false;
        for row in DATA.iter() {
            if row.check_and_print(input) {
                found = true;
                println!("---"); // 匹配行之间的分隔符
            }
        }

        if !found {
            println!("未找到匹配项: '{}'", input);
        }
    }
}