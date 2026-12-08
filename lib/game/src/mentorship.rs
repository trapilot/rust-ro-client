#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MentorshipAction {
    List,
    TakeDisciple,
    AskForMentor,
    Leave,
    Transfer,
}

impl MentorshipAction {
    pub fn from_u8(value: u8) -> Option<Self> {
        match value {
            0 => Some(Self::List),
            1 => Some(Self::TakeDisciple),
            2 => Some(Self::AskForMentor),
            3 => Some(Self::Leave),
            4 => Some(Self::Transfer),
            _ => None,
        }
    }

    pub fn to_u8(self) -> u8 {
        match self {
            Self::List => 0,
            Self::TakeDisciple => 1,
            Self::AskForMentor => 2,
            Self::Leave => 3,
            Self::Transfer => 4,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MentorshipRole {
    Mentor,
    Disciple,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MentorshipMember {
    pub char_id: u32,
    pub role: MentorshipRole,
    pub level: u16,
    pub online: bool,
    pub name: String,
}

pub fn result_message(code: u8, name: &str) -> Option<String> {
    let text = match code {
        0 => format!("Bạn và {name} đã kết thành sư đồ."),
        1 => format!("Quan hệ sư đồ với {name} đã kết thúc."),
        2 => format!("{name} đã từ chối."),
        3 if name.is_empty() => "Người đó không ở gần bạn.".to_string(),
        3 => format!("{name} không ở gần bạn."),
        4 => "Cấp độ của hai người chưa phù hợp.".to_string(),
        5 => "Sư phụ đã nhận đủ đệ tử.".to_string(),
        6 => "Đệ tử đã có sư phụ, hoặc hai người đã là sư đồ.".to_string(),
        7 => "Hai người không phải sư đồ.".to_string(),
        8 => "Một trong hai người đang bận, hãy thử lại sau.".to_string(),
        9 => "Hôm nay đã hết thời gian truyền công.".to_string(),
        10 => format!("Bắt đầu truyền công với {name}."),
        11 => "Truyền công đã kết thúc.".to_string(),
        12 => "Lời mời đã hết hạn.".to_string(),
        13 => format!("Đã gửi lời mời đến {name}."),
        14 => "Chức năng sư đồ đang tạm đóng.".to_string(),
        _ => return None,
    };
    Some(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mentorship_result_messages() {
        let expected = [
            "Bạn và An đã kết thành sư đồ.",
            "Quan hệ sư đồ với An đã kết thúc.",
            "An đã từ chối.",
            "An không ở gần bạn.",
            "Cấp độ của hai người chưa phù hợp.",
            "Sư phụ đã nhận đủ đệ tử.",
            "Đệ tử đã có sư phụ, hoặc hai người đã là sư đồ.",
            "Hai người không phải sư đồ.",
            "Một trong hai người đang bận, hãy thử lại sau.",
            "Hôm nay đã hết thời gian truyền công.",
            "Bắt đầu truyền công với An.",
            "Truyền công đã kết thúc.",
            "Lời mời đã hết hạn.",
            "Đã gửi lời mời đến An.",
            "Chức năng sư đồ đang tạm đóng.",
        ];
        for (code, text) in expected.iter().enumerate() {
            assert_eq!(
                result_message(code as u8, "An").as_deref(),
                Some(*text),
                "code {code}"
            );
        }
        assert_eq!(
            result_message(3, "").as_deref(),
            Some("Người đó không ở gần bạn.")
        );
        assert_eq!(result_message(15, "An"), None);
        assert_eq!(result_message(99, "An"), None);
    }
}
