# Kế hoạch demo sáu lĩnh vực, theo bản đặc tả bạn bổ sung

## Nhận xét về đặc tả
- Đủ và rõ. Phạm vi tăng từ khoảng 24 bảng lên khoảng 63 resource, nên cần chia hai đợt.
- Đã thấy trong 0.3.1: nhiều panel, form lồng, nhiều-nhiều, cây, kanban, lịch, nháp, lịch sử phiên bản, thư viện media.
- Cũng đã có: import và export CSV, phân quyền field và record, biểu đồ cột, đường, vùng, tròn, nội dung đa ngôn ngữ.

## Chỗ thư viện chưa làm sẵn
- Hẹn giờ xuất bản: chưa có (issue #33). Đề xuất: lưu ngày hẹn, một task của app đến giờ thì publish.
- Quy trình duyệt nhiều bước: chưa có sẵn (#34). Đề xuất: cột trạng thái, custom action và quyền.
- Xem trước bản chưa lưu: chưa có (#35). Demo chỉ xem trước bản đã lưu.
- Ẩn hiện field theo giá trị đang gõ: chưa thấy; `visible_when` chỉ dựa trên record đã lưu.
- Trừ tồn kho, MRR, lương, điểm tổng kết, trùng lịch, sĩ số: là code của app trong hook và action.

## Khung chung
- Một app, sáu panel `/admin-ecommerce`, `/admin-saas`, `/admin-hr`, `/admin-cms`, `/admin-erp`, `/admin-education`.
- Một tài khoản, đăng nhập riêng từng panel. Trang `/` dẫn vào sáu panel. Chuyển `/admin` cũ sang E-commerce.
- Giữ `activeadmin` 0.3.1 và SQLite. Tiếng Anh trước, tiếng Việt sau.
- Panel nào cũng có dashboard, tìm kiếm, lọc, scope, phân quyền, lịch sử thay đổi.
- Thêm vài vai trò mẫu (quản trị, nhân viên, chỉ xem) để trình diễn phân quyền.

## Đặc trưng nghiệp vụ từng lĩnh vực

### 1. E-commerce
- Resource: Products, Variants, Categories (phân cấp), Orders, Order Items, Customers, Payments, Shipments, Coupons, Refunds, Inventory, Reviews.
- Workflow đơn: Pending → Confirmed → Processing → Shipped → Delivered; hủy, hoàn tiền.
- Luật: tự tính subtotal, giảm giá (% hoặc số tiền), thuế, total; kiểm tồn trước khi xác nhận.
- Action: Confirm, Ship, Cancel, Refund; xác nhận hoặc hủy hàng loạt.
- Dashboard: doanh thu theo ngày/tháng, số đơn, giá trị trung bình, bán chạy, đơn chờ, sắp hết hàng.

### 2. SaaS
- Resource: Users, Plans, Plan Features, Subscriptions, Invoices, Payments, Payment Methods, Usage Metrics, Subscription History.
- Trạng thái: Trialing, Active, Past Due, Canceled, Expired.
- Luật: theo dõi hạn dùng thử và ngày gia hạn, phát hiện thanh toán lỗi, cảnh báo sắp hết hạn, ghi lịch sử đổi gói.
- Action: Upgrade, Downgrade, Extend Trial, Cancel, Reactivate, Mark Invoice Paid.
- Dashboard: MRR, ARR, đăng ký đang hoạt động, churn, đăng ký mới, tỷ lệ chuyển đổi trial, thanh toán lỗi.

### 3. HR
- Resource: Employees, Departments (cây), Positions, Contracts, Attendance, Leave Requests, Work Schedules, Payroll, Performance Reviews, Documents.
- Workflow: nghỉ phép Pending → Approved/Rejected; hợp đồng Draft → Active → Expired/Terminated.
- Luật: kiểm số ngày phép còn lại, tính giờ làm, lương = cơ bản + phụ cấp − khấu trừ; lương chỉ HR thấy.
- Action: Approve, Reject, Check In, Check Out, Generate Payroll, Export.
- Dashboard: tổng và đang làm, theo phòng ban, tỷ lệ chuyên cần, đơn chờ duyệt, hợp đồng sắp hết hạn, quỹ lương.

### 4. CMS
- Resource: Posts, Pages, Categories, Tags, Authors, Media, Comments, Post Versions, SEO metadata.
- Workflow: Draft → Pending Review → Published; Scheduled, Archived.
- Luật: slug tự sinh từ title, đa ngôn ngữ, lưu và khôi phục phiên bản.
- Action: Submit, Approve, Publish, Schedule, Unpublish, Restore.
- Dashboard: tổng, đã đăng, nháp, chờ duyệt, đã hẹn, lượt xem, xem nhiều nhất, theo danh mục.

### 5. ERP
- Resource: SKUs, Warehouses, Inventory, Suppliers, Purchase Orders và Items, Goods Receipts, Goods Issues, Transfers, Adjustments, Transactions.
- Workflow đơn mua: Draft → Submitted → Approved → Received; Canceled.
- Luật: nhập/xuất tự cập nhật tồn trong một transaction, không xuất quá tồn, cảnh báo dưới ngưỡng, mọi thay đổi kho có lịch sử.
- Action: Submit, Approve, Receive, Issue, Transfer, Adjust; import và export CSV.
- Dashboard: giá trị tồn (theo kho), số sản phẩm, số kho, sắp hết, đơn mua chờ, giao dịch gần đây.

### 6. Education
- Resource: Courses, Subjects, Semesters, Classes, Students, Teachers, Enrollments, Schedules, Attendance, Exams, Grades, Tuition, Certificates.
- Workflow ghi danh: Pending → Approved → Enrolled hoặc Rejected; học phí Paid/Unpaid/Overdue.
- Luật: sĩ số tối đa, chống trùng lịch, điểm danh theo buổi, tổng kết từ Assignment, Midterm, Final.
- Action: Enroll, Approve, Record Attendance, Publish Grades, Mark Paid, Generate Certificate.
- Dashboard: học viên, giáo viên, khóa và lớp đang mở, ghi danh, chuyên cần, học phí, học viên theo khóa.

## Đợt 1: mỗi panel một workflow chạy trọn
- E-commerce: Products, Variants, Categories, Customers, Orders, Order Items; xác nhận đơn và kiểm tồn.
- Education: Courses, Classes, Students, Teachers, Enrollments; duyệt ghi danh và kiểm sĩ số.
- HR: Employees, Departments, Positions, Attendance, Leave Requests; duyệt nghỉ, ẩn lương.
- SaaS: Users, Plans, Subscriptions, Invoices; đổi gói, đánh dấu đã trả.
- CMS: Posts, Categories, Tags, Media; nháp, xuất bản, khôi phục phiên bản.
- ERP: Products, Warehouses, Inventory, Suppliers, Purchase Orders, Transactions; nhận hàng cập nhật tồn.

## Đợt 2: resource còn lại
- Thanh toán, vận chuyển, hợp đồng, bảng lương, thi cử, chứng chỉ, chuyển kho và các phần còn lại trong đặc tả.

## Cách làm
1. Khung sáu panel trước.
2. E-commerce đợt 1, bạn duyệt, rồi nhân ra các panel khác theo thứ tự trên.
3. Duyệt bảng của từng panel trước khi sinh record.
4. Mỗi panel: `cargo test` và thử trên trình duyệt.
5. Thiếu tính năng ở thư viện thì ghi lại để bạn quyết, không tự sửa stationmaster.

## Dữ liệu mẫu
- Chưa sinh record. Duyệt bảng của từng panel xong mới viết task `seed_demo`.
- Dự kiến: danh mục 5–20 dòng, bảng chính 50–200, giao dịch khoảng 500; không xóa dữ liệu cũ.

## Tính năng dùng chung (cả sáu panel)
- Danh sách: phân trang, sắp xếp, tìm kiếm, lọc, scope, cột và ô tùy biến, action trên dòng và hàng loạt, trạng thái trống.
- Form: kiểm tra dữ liệu, field theo điều kiện, form lồng, chọn quan hệ, rich text, upload, layout, field chỉ đọc.
- Action: hộp xác nhận, quyền theo action, kiểm tra workflow trước khi chạy.
- Khác: nhóm menu, breadcrumb, custom page, custom component, đổi giao diện, đa ngôn ngữ, lịch sử thay đổi, CSV.
- Extension API: một plugin chung (badge trạng thái) gắn vào cả sáu panel.

## Tiêu chí "xong" cho một panel
- CRUD và quan hệ chạy được, không viết frontend riêng cho CRUD.
- Workflow chính chạy trọn; chuyển trạng thái sai bị từ chối.
- Quyền đúng ở resource, action và field, có test.
- Có dashboard, lịch sử thay đổi, export; `cargo test` đạt và đã thử trên trình duyệt.

## E-commerce đợt 1: thiết kế đề xuất (chờ bạn duyệt)

### Bảng và quan hệ (mọi bảng có `id`, `created_at`, `updated_at`)
- `categories` (đã có): thêm `parent_id` → categories.
- `products` (đã có: name, price, description, active, published_on, category_id): thêm `image`.
- `product_variants`: product_id, sku (duy nhất), size, color, price, stock.
- `customers`: name, email (duy nhất), phone, address.
- `orders`: code (duy nhất), customer_id, status, ordered_at, discount, tax, subtotal, total, note.
- `order_items`: order_id, variant_id, quantity, unit_price, line_total.
- `users` (đã có): thêm `role`.

### Vai trò
- `admin`: làm mọi việc.
- `staff`: tạo, sửa đơn và khách; Confirm, Ship; không xóa, không hủy đơn đã giao.
- `viewer`: chỉ xem, không export.

### Quy tắc nghiệp vụ (mặc định đề xuất)
- Tiền VND, thuế 10% tính sau giảm giá.
- `unit_price` chép từ variant lúc tạo đơn, đổi giá sau này không ảnh hưởng đơn cũ.
- Trừ kho khi Confirm; hủy đơn đã trừ thì hoàn kho.
- Chỉ sửa dòng hàng khi đơn còn Pending.
- Đi đúng thứ tự Pending → Confirmed → Processing → Shipped → Delivered; hủy được trước khi Shipped.
- Xác nhận hàng loạt: đơn đủ hàng thì xác nhận, đơn thiếu hàng giữ nguyên và báo mã đơn.
- 101 sản phẩm cũ chưa có variant: task seed sau này tạo một variant mặc định cho mỗi sản phẩm.


## Tiến độ (2026-12-31)
- Xong: sáu panel và trang `/`; E-commerce đợt 1 (bảng, resource, vai trò, workflow đơn, dashboard), 32 test đạt.
- Chưa: dữ liệu mẫu, thử upload ảnh và bấm action trên trình duyệt, plugin badge dùng chung, tiếng Việt, năm panel còn lại.
- Hạn chế: chưa thấy cách cấm riêng quyền export cho `viewer`; `ordered_at` không sửa được trên form.
- Đã seed E-commerce (`cargo loco task seed_demo`): 137 sản phẩm, 330 variant, 100 khách, 500 đơn; thêm lưới, kanban, timeline, scope, icon, dashboard có xu hướng.
- Còn lại: nút action không ẩn theo trạng thái đơn (0.3.1 chưa thấy hỗ trợ); ảnh sản phẩm là ảnh vẽ tạm.

## Tiến độ sau khi làm hết (2026-12-31)
- Xong: E-commerce đợt 2 (coupon, payment, shipment, refund, lịch sử kho, review, trang báo cáo tồn); SaaS, HR, CMS, ERP, Education có resource, workflow, dashboard và dữ liệu mẫu.
- Dùng chung: trang quản lý nhân viên và ba vai trò, phiên bản, import CSV, thùng rác (products), plugin `stock-level`, tiếng Việt cho tên resource và field.
- Seed: `cargo loco task seed_demo password:<mật khẩu>`.
- Chưa làm: CMS đa ngôn ngữ nội dung; tự đăng bài đã hẹn, tự hết hạn đăng ký, tự đánh dấu quá hạn (đang bấm tay); tiếng Việt cho nhóm menu, scope, action, trạng thái, card.
- Chưa có test: phân quyền của năm panel mới. Chưa thử trên trình duyệt: upload ảnh/tệp, import CSV, thùng rác, phiên bản, kéo thả kanban, tài khoản staff/viewer.

## Cấu trúc và giao diện riêng (2026-12-31)
- `src/admin/<ngành>/`: mỗi panel một thư mục (`mod.rs`, resource theo nhóm, `dashboard.rs`, `pages.rs` hoặc `desk.rs`).
- `assets/admin/base.{css,js}` dùng chung; `<ngành>.{css,js}` cho từng panel; gắn bằng macro `skin!` (`src/admin/skin.rs`). CSS/JS được nhúng lúc build nên sửa xong phải chạy lại app.
- Script riêng phải gửi `Authorization: Bearer` (token của panel trong `localStorage`); xem `demo.headers` trong `base.js`.
- Màn hình riêng: Fulfilment, Stock report, Revenue, Org chart, Attendance map, Editorial desk, Stock matrix, This week, Gradebook.
- Màn hình riêng chưa có tiếng Việt, chưa có test, chưa thử trên màn hình hẹp.

## Nghiệp vụ nối liền (2026-12-31)
- Một sổ kho: `src/admin/stock.rs`; `product_variants.stock` = tổng các kho. Ô "stock" nhập trên form được ghi thành điều chỉnh kho.
- Thanh toán theo đơn: `src/admin/ecommerce/money.rs`.
- `cargo loco task daily` (đặt cron mỗi ngày): đăng bài hẹn, hết trial, hóa đơn gia hạn, quá hạn, hết hạn hợp đồng.
- HR: chặn nghỉ trùng và check in khi đang nghỉ, hủy phép hoàn ngày, một hợp đồng hiệu lực, lương trừ ngày vắng.
- Test: `tests/requests/rules.rs`.
- Ngày phép chỉ tính thứ 2 đến thứ 6.
- Đổi gói giữa kỳ: nâng gói lập hóa đơn phần chênh, hạ gói ghi số dư trừ vào hóa đơn sau (`src/admin/saas/invoicing.rs`).
- Mua hàng nhận từng phần ở dòng mua hàng; có "đóng thiếu".
- Rút lớp hủy học phí chưa đóng; chứng chỉ cần đi học ít nhất 80%.
- Tiếng Việt: `config/locales/vi.yml` và bảng chữ trong `assets/admin/base.js`.
- Test: thêm `tests/requests/more_rules.rs` (gồm phân quyền staff/viewer).
- Ngày lễ (HR) không tính vào ngày phép và ngày công; đơn nghỉ có loại "không lương".
- Thông báo lỗi nghiệp vụ được dịch ở `src/admin/say.rs`; câu mới phải thêm vào đó.
- Chưa làm: tiêu đề cột của bảng trên dashboard và tên cột trong hộp thoại xuất file còn tiếng Anh (cần `activeadmin` hỗ trợ); chưa thử tải ảnh, nhập CSV, thùng rác, khôi phục phiên bản trên trình duyệt; chưa làm cho điện thoại.
