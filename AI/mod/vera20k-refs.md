# Nguồn tham chiếu VERA20K — 19/11/2026

`D:\games\Ra2\vera20k-main` là bản chụp mã nguồn **VERA20K** (github.com/YuriPlanet/vera20k): engine viết lại cho Yuri's Revenge bằng Rust, GPLv3 + điều khoản bổ sung, của Halvor Nikolai Rusten và cộng tác viên. **Không phải** phần của dự án Ra2026 và **không** nằm trong repo này.

## Dùng làm gì

Chỉ dùng làm **nguồn đối chiếu kiến thức** cho Mod Editor. Không sao chép mã, không sao chép nguyên văn tài liệu (sẽ là tác phẩm phái sinh, buộc GPLv3). Những gì lấy về đều là **sự kiện kiểm chứng được** (tên khóa, giá trị engine nhận, giá trị gốc), lời giải thích trong Mod Editor do dự án này tự viết bằng tiếng Việt.

| Lấy từ | Dùng cho |
|---|---|
| `src/rules/*.rs` (doc-comment của ~1.400 khóa luật, kèm giá trị gốc và địa chỉ hàm trong `gamemd.exe`) | Bảng `KEYDOC` trong `AI/tools/src/mod-editor/template.html` |
| `src/rules/locomotor_type.rs` — bảng 9 CLSID locomotor engine thực sự cài, 13 tên `MovementZone` engine nhận | `LOCOMOTOR`, `LOCO_DEAD`, `MZ`, phần "Kiểm tra luật" |
| `src/rules/object_type.rs` — 18 tên khả năng lên cấp (`Ability::NAMES`) | `ABILITY`, kiểm tra `VeteranAbilities` / `EliteAbilities` |
| `docs/dormant-stock-rules.md` | Ghi chú `Assaulter=` (bản gốc không bật cho lính nào) |

## Hai điều bất ngờ, đều đã kiểm chứng trong file luật của chính mình

1. **`MovementZone=Subterannean`** — engine viết thiếu một chữ *r*. Viết đúng chính tả ("Subterranean") thì engine **không nhận** và trả về vùng không hợp lệ (-1). File luật của bản mod YR cũng dùng dạng thiếu chữ, tức là đúng.
2. **Locomotor Mech `{55D141B8-DB94-11D1-AC98-006008055BB5}`** của Tiberian Sun: `gamemd.exe` không cài locomotor này. Bản mod trong `expandmd03.mix` gán nó cho quân `GOLIATH` → quân đó chạy như xe thường, `WalkRate=4` vô nghĩa.

## Ghi chú về VERA20K như một lựa chọn khác

VERA20K giải quyết được những giới hạn mà Ra2026 không sửa nổi (engine một luồng → giật khi đông quân; cnc-ddraw phóng hình; đăng ký registry/COM trên Windows 11). Nhưng nó cần **bản Yuri's Revenge mua hợp pháp** từ Steam/EA, trong khi Ra2026 dựa trên bản repack. Nếu muốn giới thiệu trong README thì nên nói rõ điều kiện đó.
