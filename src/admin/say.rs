//! The business rules answer in English; this turns their messages into
//! Vietnamese for readers of the Vietnamese panel.

use axum::{
    body::{to_bytes, Body},
    extract::Request,
    http::{header, HeaderMap},
    middleware::Next,
    response::Response,
};
use serde_json::Value;

/// What a rule says, and how to say it in Vietnamese. `{}` stands for a part
/// kept as it is (a number, a code, a status).
const PHRASES: &[(&str, &str)] = &[
    ("{} has not enough stock", "{} không đủ hàng trong kho"),
    ("{} already checked in today", "{} hôm nay đã chấm công vào"),
    ("{} is not checked in", "{} chưa chấm công vào"),
    ("{} is on approved leave today", "{} hôm nay đang nghỉ phép"),
    ("{} has no plan to move to", "{} không còn gói nào để đổi"),
    ("{} is {}, not trialing", "{} đang {}, không phải dùng thử"),
    ("This order is not paid yet", "Đơn này chưa thanh toán"),
    ("needs 80% attendance", "cần đi học ít nhất 80%"),
    (
        "needs a published grade of 50 or more",
        "cần điểm đã công bố từ 50 trở lên",
    ),
    (
        "A line needs a variant and a quantity",
        "Mỗi dòng cần biến thể và số lượng",
    ),
    (
        "A posted document can't change",
        "Phiếu đã ghi sổ thì không sửa được",
    ),
    ("Check out is before check in", "Giờ ra sớm hơn giờ vào"),
    (
        "Choose another warehouse to move to",
        "Hãy chọn kho nhận khác",
    ),
    ("Choose both dates", "Hãy chọn cả hai ngày"),
    ("Choose both times", "Hãy chọn cả giờ bắt đầu và kết thúc"),
    (
        "coupon {} is no longer valid",
        "mã giảm giá {} không còn hiệu lực",
    ),
    (
        "coupon {} needs at least {}",
        "mã giảm giá {} cần đơn từ {}",
    ),
    ("This order has no lines", "Đơn này chưa có dòng nào"),
    (
        "Set Publish at to a future time first",
        "Hãy đặt Publish at vào một thời điểm trong tương lai",
    ),
    ("Month must look like 2026-12", "Tháng có dạng 2026-12"),
    ("not found", "không tìm thấy"),
    ("only {} in stock", "chỉ còn {} trong kho"),
    ("only {} days of leave left", "chỉ còn {} ngày phép"),
    ("only {} still to come", "chỉ còn {} chưa nhận"),
    (
        "Only a draft order takes new lines",
        "Chỉ đơn nháp mới thêm được dòng",
    ),
    (
        "Only a pending order can change its customer or discount",
        "Chỉ đơn chờ xác nhận mới đổi được khách hoặc giảm giá",
    ),
    (
        "The lines can only be changed while the order is pending",
        "Chỉ sửa được dòng hàng khi đơn đang chờ xác nhận",
    ),
    (
        "Only a pending request can be edited",
        "Chỉ sửa được đơn đang chờ duyệt",
    ),
    (
        "Only admins run payroll",
        "Chỉ quản trị viên được tính lương",
    ),
    (
        "This leave overlaps leave that is already approved",
        "Trùng với đơn nghỉ đã duyệt",
    ),
    (
        "Published grades can't change",
        "Điểm đã công bố thì không sửa được",
    ),
    ("Room {} is taken then", "Phòng {} đã có lớp vào giờ đó"),
    ("The amount is too large", "Số tiền quá lớn"),
    ("This class is full ({} seats)", "Lớp đã đủ {} chỗ"),
    ("the coupon is gone", "mã giảm giá không còn"),
    (
        "This employee already has a contract in force",
        "Nhân viên đã có hợp đồng hiệu lực",
    ),
    (
        "The leave covers no working day",
        "Đơn nghỉ không có ngày làm việc nào",
    ),
    (
        "The leave ends before it starts",
        "Ngày kết thúc trước ngày bắt đầu",
    ),
    (
        "The lesson ends before it starts",
        "Giờ kết thúc trước giờ bắt đầu",
    ),
    ("This order is {}", "Đơn đang ở trạng thái {}"),
    (
        "The quantity must be more than zero",
        "Số lượng phải lớn hơn 0",
    ),
    (
        "This student is already in this class",
        "Học viên đã ở trong lớp này",
    ),
    (
        "The teacher has another class then",
        "Giáo viên có lớp khác vào giờ đó",
    ),
    (
        "The timetable overlaps another class of this student",
        "Trùng lịch với lớp khác của học viên",
    ),
    ("There is no such variant", "Không có biến thể này"),
    ("is {}", "đang {}"),
    ("{} is {}", "{} đang {}"),
];

/// A stored status, as named inside a message.
const STATUSES: &[(&str, &str)] = &[
    ("active", "đang hoạt động"),
    ("approved", "đã duyệt"),
    ("archived", "lưu trữ"),
    ("canceled", "đã hủy"),
    ("cancelled", "đã hủy"),
    ("confirmed", "đã xác nhận"),
    ("delivered", "đã giao"),
    ("draft", "nháp"),
    ("enrolled", "đang học"),
    ("expired", "hết hạn"),
    ("paid", "đã trả"),
    ("past_due", "nợ phí"),
    ("pending", "chờ xử lý"),
    ("posted", "đã ghi sổ"),
    ("processing", "đang đóng gói"),
    ("published", "đã đăng"),
    ("received", "đã nhận"),
    ("refunded", "đã hoàn"),
    ("rejected", "bị từ chối"),
    ("shipped", "đã gửi"),
    ("submitted", "đã gửi duyệt"),
    ("trialing", "dùng thử"),
    ("withdrawn", "đã rút"),
];

/// The parts of `message` where `pattern` has `{}`.
fn captures<'a>(pattern: &str, message: &'a str) -> Option<Vec<&'a str>> {
    let mut texts = pattern.split("{}");
    let mut rest = message.strip_prefix(texts.next()?)?;
    let mut found = Vec::new();
    let mut texts = texts.peekable();
    while let Some(text) = texts.next() {
        let end = match (texts.peek().is_none(), text.is_empty()) {
            (true, true) => rest.len(),
            (true, false) => rest.strip_suffix(text)?.len(),
            (false, _) => rest.find(text)?,
        };
        found.push(&rest[..end]);
        rest = &rest[(end + text.len()).min(rest.len())..];
    }
    (pattern.contains("{}") || rest.is_empty()).then_some(found)
}

pub fn vietnamese(message: &str) -> String {
    // Several refusals come in one line.
    message.split("; ").map(one).collect::<Vec<_>>().join("; ")
}

fn one(message: &str) -> String {
    // "#12: rule" keeps its record number.
    if let Some((id, rest)) = message.split_once(": ") {
        if id.starts_with('#') {
            return format!("{id}: {}", one(rest));
        }
    }
    for (english, local) in PHRASES {
        if let Some(found) = captures(english, message) {
            let mut parts = local.split("{}");
            let mut out = parts.next().unwrap_or_default().to_owned();
            for (value, text) in found.iter().zip(parts) {
                let status = STATUSES.iter().find(|s| s.0 == *value);
                out.push_str(status.map_or(value, |s| s.1));
                out.push_str(text);
            }
            return out;
        }
    }
    message.to_owned()
}

fn reads_vietnamese(headers: &HeaderMap) -> bool {
    let text = |name: &str| headers.get(name).and_then(|v| v.to_str().ok());
    text("x-locale")
        .or_else(|| text(header::ACCEPT_LANGUAGE.as_str()))
        .is_some_and(|v| v.trim_start().starts_with("vi"))
}

fn translate(value: &mut Value) {
    match value {
        Value::String(text) => *text = vietnamese(text),
        Value::Array(items) => items.iter_mut().for_each(translate),
        Value::Object(map) => map.values_mut().for_each(translate),
        _ => {}
    }
}

/// Rewrites the messages of a panel's refusals.
pub async fn layer(request: Request, next: Next) -> Response {
    let ours = request.uri().path().starts_with("/admin-") && reads_vietnamese(request.headers());
    let response = next.run(request).await;
    if !ours || !response.status().is_client_error() {
        return response;
    }
    let (mut parts, body) = response.into_parts();
    let Ok(bytes) = to_bytes(body, 1 << 20).await else {
        return Response::from_parts(parts, Body::empty());
    };
    let Ok(mut json) = serde_json::from_slice::<Value>(&bytes) else {
        return Response::from_parts(parts, Body::from(bytes));
    };
    translate(&mut json);
    parts.headers.remove(header::CONTENT_LENGTH);
    Response::from_parts(parts, Body::from(json.to_string()))
}

#[cfg(test)]
mod tests {
    use super::vietnamese;

    #[test]
    fn keeps_numbers_and_leaves_unknown_text() {
        for (english, local) in [
            (
                "#447: This order is not paid yet",
                "#447: Đơn này chưa thanh toán",
            ),
            (
                "ORD-1 has not enough stock",
                "ORD-1 không đủ hàng trong kho",
            ),
            ("#3: only 2 days of leave left", "#3: chỉ còn 2 ngày phép"),
            ("#5: needs 80% attendance", "#5: cần đi học ít nhất 80%"),
            (
                "coupon TET needs at least 500",
                "mã giảm giá TET cần đơn từ 500",
            ),
            ("Something else", "Something else"),
            ("#497: is pending", "#497: đang chờ xử lý"),
        ] {
            assert_eq!(vietnamese(english), local, "{english}");
        }
    }
}
