//! Finance category Lucide icons matching Python `category_icon_display`.

use gpui_kit::assets::IconName as LucideIcon;

const FALLBACK: &str = "tags";

/// Map a category emoji to a Lucide ID.
pub fn lucide_name_for_emoji(emoji: &str) -> &'static str {
    let raw = emoji.trim();
    if raw.is_empty() {
        return FALLBACK;
    }
    if let Some(name) = emoji_to_lucide(raw) {
        return name;
    }
    let stripped = raw.replace('\u{fe0f}', "");
    emoji_to_lucide(&stripped).unwrap_or(FALLBACK)
}

/// Prefer an explicit `icon_lucide` override, otherwise resolve from emoji.
pub fn resolve_category_lucide(emoji: &str, lucide_name: &str) -> &'static str {
    let override_name = lucide_name.trim();
    if !override_name.is_empty() {
        if let Some(found) = known_lucide(override_name) {
            return found;
        }
    }
    lucide_name_for_emoji(emoji)
}

/// Parse a finance Lucide ID into a gallery icon.
pub fn lucide_icon(name: &str) -> Option<LucideIcon> {
    Some(match name {
        "plug" => LucideIcon::Plug,
        "spray-can" => LucideIcon::SprayCan,
        "book-open" => LucideIcon::BookOpen,
        "coffee" => LucideIcon::Coffee,
        "baby" => LucideIcon::Baby,
        "shirt" => LucideIcon::Shirt,
        "graduation-cap" => LucideIcon::GraduationCap,
        "clapperboard" => LucideIcon::Clapperboard,
        "refresh-cw" => LucideIcon::RefreshCw,
        "utensils" => LucideIcon::Utensils,
        "shopping-cart" => LucideIcon::ShoppingCart,
        "armchair" => LucideIcon::Armchair,
        "gift" => LucideIcon::Gift,
        "hospital" => LucideIcon::Hospital,
        "hotel" => LucideIcon::Hotel,
        "house" => LucideIcon::House,
        "laptop" => LucideIcon::Laptop,
        "scale" => LucideIcon::Scale,
        "circle-help" => LucideIcon::CircleQuestionMark,
        "user" => LucideIcon::User,
        "dog" => LucideIcon::Dog,
        "credit-card" => LucideIcon::CreditCard,
        "receipt" => LucideIcon::Receipt,
        "wrench" => LucideIcon::Wrench,
        "volleyball" => LucideIcon::Volleyball,
        "pencil" => LucideIcon::Pencil,
        "ticket" => LucideIcon::Ticket,
        "toy-brick" => LucideIcon::ToyBrick,
        "car" => LucideIcon::Car,
        "zap" => LucideIcon::Zap,
        "handshake" => LucideIcon::Handshake,
        "undo-2" => LucideIcon::Undo2,
        "briefcase" => LucideIcon::Briefcase,
        "party-popper" => LucideIcon::PartyPopper,
        "landmark" => LucideIcon::Landmark,
        "users" => LucideIcon::Users,
        "wallet" => LucideIcon::Wallet,
        "shopping-bag" => LucideIcon::ShoppingBag,
        "tags" => LucideIcon::Tags,
        _ => return None,
    })
}

/// Semantic stroke for a category Lucide ID.
pub fn category_color(name: &str) -> u32 {
    match name {
        "utensils" | "coffee" | "shopping-cart" | "shopping-bag" | "dog" | "baby" | "pencil" => {
            0xFF_A0_00
        }
        "car" | "scale" | "book-open" | "graduation-cap" => 0x3A_78_BC,
        "plug" | "zap" | "gift" | "party-popper" | "ticket" | "toy-brick" => 0xC4_9A_2A,
        "house" | "hotel" | "armchair" | "user" | "users" | "refresh-cw" | "undo-2" => 0x03_83_87,
        "laptop" | "wrench" | "receipt" | "clapperboard" | "shirt" | "circle-help" | "tags" => {
            0x3D_8F_AD
        }
        "wallet" | "credit-card" | "landmark" | "volleyball" => 0x4C_AF_50,
        "briefcase" | "handshake" => 0x35_96_5F,
        "hospital" | "spray-can" => 0xCC_58_4C,
        _ => 0x3D_8F_AD,
    }
}

fn known_lucide(name: &str) -> Option<&'static str> {
    lucide_icon(name).map(|_| match name {
        "plug" => "plug",
        "spray-can" => "spray-can",
        "book-open" => "book-open",
        "coffee" => "coffee",
        "baby" => "baby",
        "shirt" => "shirt",
        "graduation-cap" => "graduation-cap",
        "clapperboard" => "clapperboard",
        "refresh-cw" => "refresh-cw",
        "utensils" => "utensils",
        "shopping-cart" => "shopping-cart",
        "armchair" => "armchair",
        "gift" => "gift",
        "hospital" => "hospital",
        "hotel" => "hotel",
        "house" => "house",
        "laptop" => "laptop",
        "scale" => "scale",
        "circle-help" => "circle-help",
        "user" => "user",
        "dog" => "dog",
        "credit-card" => "credit-card",
        "receipt" => "receipt",
        "wrench" => "wrench",
        "volleyball" => "volleyball",
        "pencil" => "pencil",
        "ticket" => "ticket",
        "toy-brick" => "toy-brick",
        "car" => "car",
        "zap" => "zap",
        "handshake" => "handshake",
        "undo-2" => "undo-2",
        "briefcase" => "briefcase",
        "party-popper" => "party-popper",
        "landmark" => "landmark",
        "users" => "users",
        "wallet" => "wallet",
        "shopping-bag" => "shopping-bag",
        "tags" => "tags",
        _ => FALLBACK,
    })
}

fn emoji_to_lucide(emoji: &str) -> Option<&'static str> {
    Some(match emoji {
        "🔌" => "plug",
        "💄" => "spray-can",
        "📖" => "book-open",
        "☕" => "coffee",
        "👶" => "baby",
        "👕" => "shirt",
        "📚" => "graduation-cap",
        "🎬" => "clapperboard",
        "🔄" => "refresh-cw",
        "🍔" => "utensils",
        "🛒" => "shopping-cart",
        "🪑" => "armchair",
        "🎁" => "gift",
        "🏥" => "hospital",
        "🏨" => "hotel",
        "🏠" => "house",
        "💻" => "laptop",
        "⚖" | "⚖️" => "scale",
        "❓" => "circle-help",
        "👤" => "user",
        "🐕" => "dog",
        "💳" => "credit-card",
        "🧾" => "receipt",
        "🔧" => "wrench",
        "⚽" => "volleyball",
        "✏" | "✏️" => "pencil",
        "🎫" => "ticket",
        "🧸" => "toy-brick",
        "🚗" => "car",
        "⚡" => "zap",
        "🤝" => "handshake",
        "↩" | "↩️" => "undo-2",
        "💼" => "briefcase",
        "🎉" => "party-popper",
        "🏛" | "🏛️" => "landmark",
        "👥" => "users",
        "💰" => "wallet",
        "🛍" | "🛍️" => "shopping-bag",
        _ => return None,
    })
}
