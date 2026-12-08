#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MentorshipAction {
    List,
    TakeDisciple,
    AskForMentor,
    Leave,
    Transfer,
}

impl MentorshipAction {
    pub fn from_u8(_value: u8) -> Option<Self> {
        None
    }

    pub fn to_u8(self) -> u8 {
        0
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

pub fn result_message(_code: u8, _name: &str) -> Option<String> {
    None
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
