#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Locale {
    ZhCn,
    EnUs,
}

impl Locale {
    pub fn detect_system() -> Self {
        for key in ["LANG", "LC_ALL", "LC_MESSAGES"] {
            if let Ok(value) = std::env::var(key) {
                let lower = value.to_ascii_lowercase();
                if lower.starts_with("en") {
                    return Locale::EnUs;
                }
                if lower.starts_with("zh") {
                    return Locale::ZhCn;
                }
            }
        }
        Locale::ZhCn
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Msg {
    pub zh: &'static str,
    pub en: &'static str,
}

pub fn t(locale: Locale, msg: Msg) -> &'static str {
    match locale {
        Locale::ZhCn => msg.zh,
        Locale::EnUs => msg.en,
    }
}

macro_rules! messages {
    ($($name:ident => ($zh:literal, $en:literal)),* $(,)?) => {
        $(pub const $name: Msg = Msg { zh: $zh, en: $en };)*
    };
}

messages! {
    APP_NAME => ("X MEDIA", "X MEDIA"),
    FOLDERS => ("文件夹", "FOLDERS"),
    RECENT => ("最近打开", "RECENT"),
    NO_FOLDER_OPENED => ("尚未打开文件夹", "No folder opened"),
    START_TIPS => ("快速开始", "QUICK START"),
    TIP_DROP => ("拖入文件夹即可开始", "Drop a folder to start"),
    TIP_OPEN => ("Ctrl O 选择文件夹", "Ctrl O to open a folder"),
    CURRENT_FOLDER => ("当前文件夹", "CURRENT FOLDER"),
    ITEMS => ("个项目", "items"),
    THEME_AURORA => ("极光玻璃", "Aurora Glass"),
    SEARCH_PLACEHOLDER => ("搜索当前文件夹", "Search this folder"),
    FILTER_ALL => ("全部", "All"),
    FILTER_PHOTO => ("照片", "Photos"),
    FILTER_VIDEO => ("视频", "Videos"),
    FILTER_LIVE => ("实况", "Live"),
    FILTER_AUDIO => ("音乐", "Music"),
    SORT_NAME => ("名称 A–Z", "Name A–Z"),
    SORT_NAME_DESC => ("名称 Z–A", "Name Z–A"),
    SORT_MODIFIED_NEW => ("修改时间 新→旧", "Modified newest"),
    SORT_MODIFIED_OLD => ("修改时间 旧→新", "Modified oldest"),
    SORT_SIZE_LARGE => ("大小 大→小", "Size largest"),
    SORT_SIZE_SMALL => ("大小 小→大", "Size smallest"),
    SEARCH_EMPTY => ("没有找到匹配的文件", "No matching files"),
    CLEAR_SEARCH => ("清除搜索", "Clear search"),
    OPEN_FOLDER => ("选择文件夹", "Open folder"),
    EMPTY_TITLE => ("这个文件夹里还没有媒体", "No media in this folder"),
    EMPTY_HINT => ("拖入其他文件夹，或回到上一级", "Drop another folder, or go up one level"),
    EMPTY_NO_FOLDER_TITLE => ("把文件夹拖到这里", "Drop a folder here"),
    EMPTY_NO_FOLDER_HINT => ("照片、视频、实况和音乐，在一个窗口里看完。文件只在本机读取。", "Photos, videos, Live Photos and music in one window. Files are read locally."),
    SUBFOLDERS => ("个子文件夹", "subfolders"),
    READ_ONLY => ("只读", "Read only"),
    SELECTED => ("已选择", "Selected"),
    UP => ("上一级", "Up"),
    PICK_FAILED => ("无法读取这个文件夹", "Cannot read this folder"),
    VIEWER_HINT => ("Esc 关闭 · ←/→ 切换", "Esc close · ←/→ switch"),
    LOADING => ("正在读取文件夹…", "Reading folder…"),
    WINDOW_MIN => ("最小化", "Minimize"),
    WINDOW_MAX => ("最大化", "Maximize"),
    WINDOW_CLOSE => ("关闭", "Close"),
}
