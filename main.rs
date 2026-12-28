#![allow(deprecated)]

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use rand::seq::SliceRandom;
use rand::Rng;
use sysinfo::{CpuRefreshKind, MemoryRefreshKind, Pid, ProcessRefreshKind, RefreshKind, System};
use teloxide::prelude::*;
use teloxide::types::{InputFile, MessageId, ParseMode, ReplyParameters};
use tokio::sync::{watch, RwLock};

// ══════════════════════════════════════════════════════════════════════════════
// CONFIGURATION
// ══════════════════════════════════════════════════════════════════════════════

const MAIN_OWNER_ID: u64 = 8611546668;
const INITIAL_OWNER_IDS: &[u64] = &[];

const DEFAULT_BOT_TOKENS: &[&str] = &[
"8879340072:AAF272AVTKcy0NIcXrhGAHa9fnbIDgKGZcE",
"8854528655:AAFdzE_24IkM6u1v-AiaS3SAK0HUgRfYq50",
"8528254041:AAEIJhtO-xfR6CACfOMgqYUlVYGSijet6_Q",
"8263761022:AAH0b-KsP9eEH3dgwP_R-fPPMXTUt7E0Wks"
];

const SIREN_IMAGE_URL: &str =
    "https://images.unsplash.com/photo-1579783900882-c0d3dad7b119?w=800&auto=format&fit=crop";

const UNAUTHORIZED_MSG: &str = "⚠️ 𝕬𝕮𝕮𝕰𝕾𝕾 𝕯𝕰𝕹𝕴𝕰𝕯 ⚠️\n\n\
𝒀𝒐𝒖 𝒅𝒐𝒏'𝒕 𝒉𝒂𝒗𝒆 𝒕𝒉𝒆 𝒄𝒍𝒆𝒂𝒓𝒂𝒏𝒄𝒆 𝒕𝒐 𝒕𝒐𝒖𝒄𝒉 𝑺𝑰𝑹𝑬𝑵 𝒔𝒚𝒔𝒕𝒆𝒎𝒔, 𝒃𝒖𝒅𝒅𝒚.\n\
𝑶𝒏𝒍𝒚 𝒕𝒉𝒆 𝑶𝒘𝒏𝒆𝒓 & 𝑺𝒖𝒅𝒐 𝒆𝒍𝒊𝒕𝒆 𝒉𝒐𝒍𝒅 𝒕𝒉𝒆 𝒕𝒓𝒊𝒈𝒈𝒆𝒓. 𝑩𝒂𝒄𝒌 𝒐𝒇𝒇.";

const MAIN_OWNER_ONLY_MSG: &str =
    "⛔ 𝑨𝒄𝒄𝒆𝒔𝒔 𝑫𝒆𝒏𝒊𝒆𝒅: 𝑶𝒏𝒍𝒚 𝒕𝒉𝒆 𝑴𝒂𝒊𝒏 𝑶𝒘𝒏𝒆𝒓 𝒄𝒂𝒏 𝒖𝒔𝒆 𝒕𝒉𝒊𝒔 𝒄𝒐𝒎𝒎𝒂𝒏𝒅.";

const ZW_CHARS: &[char] = &['\u{200B}', '\u{200C}', '\u{200D}', '\u{2060}', '\u{FEFF}'];

// ══════════════════════════════════════════════════════════════════════════════
// CUSTOMIZABLE NC PLACEHOLDERS
// ══════════════════════════════════════════════════════════════════════════════

const EMOJI1_PLACEHOLDERS: &[&str] = &[
    "〘☠️〙", "〘💀〙", "〘⚡〙", "〘👿〙", "〘😈〙", "〘🔥〙", "〘🩸〙", "〘⛓️〙",
    "〘🗡️〙", "〘⚔️〙", "〘🔪〙", "〘🕷️〙", "〘🕸️〙", "〘🐍〙", "〘🦂〙", "〘🐉〙",
    "〘👹〙", "〘👺〙", "〘💣〙", "〘☢️〙", "〘☣️〙", "〘♠️〙", "〘🖤〙", "〘🌑〙",
    "〘🌪️〙", "〘⛈️〙", "〘🔱〙", "〘✘〙", "〘❌〙", "〘❗〙", "〘⚠️〙", "〘🦇〙",
    "〘🐺〙", "〘🦈〙", "〘🦅〙", "〘🩻〙", "〘🧿〙", "〘🔮〙", "〘🪬〙", "〘⛧〙",
    "〘☯️〙", "〘♟️〙", "〘⚙️〙", "〘⛓〙", "〘𖤐〙", "〘✟〙", "〘♆〙", "〘⛩️〙",
];

const NC_WORD_PLACEHOLDERS: &[&str] = &[
"𝐑ᴀɴᴅ","𝐁ʜɴᴄʜᴏᴅ","𝐁ʜɴᴋᴀʟᴏᴅᴀ","𝐓ʙᴋʟ","𝐌ᴋʟ","𝐂ᴜᴅ 𝐏ɪʟʟᴇ ","𝐓ᴍᴋᴄ 𝐌ᴀʀᴜ","𝐑ᴏ 𝐁ʜɴɢᴇ 𝐊ᴇ ʟᴅᴋᴇ ","𝐂ᴠʀ 𝐊ʀ 𝐂ʜᴍʀ ","𝐇ᴄʟᴇ 𝐂ᴜᴅ ", "𝐁ʜᴀɢ 𝐊ᴜᴛᴛᴇ ","𝐑ɴɢɪɴ 𝐑ɴᴅɪ ","𝐇ʏ 𝐑ʀ 𝐊ʀ ","𝐓ᴍʙ 𝐂ʜᴩᴩʟ ","𝐌ᴀʀᴀ 𝐊ᴀɪꜱᴇ?","𝐇ᴏꜱᴛ 𝐊ʀᴅᴜ?","𝐑ᴏᴛᴇ 𝐑ᴀʜ ","𝐆ᴇɴᴏs 𝐊ᴀ 𝐋ᴜɴ 𝐂ʜᴜꜱ ","𝐆ᴇɴᴏs 𝐊ᴀ 𝐏ᴇʀ 𝐏ᴋᴅ","𝐇ɢᴅɪʏᴀ 𝐏ɪʟʟᴇ?","𝐔ʀ 𝐌ᴏᴍ 𝐏ᴜꜱꜱʏ ","𝐆ᴇɴᴏs 𝐁ᴀᴀᴩ 𝐊ᴀʜ","𝐅ᴀᴛɪ 𝐂ʜᴜᴛ ","𝐌ᴀʀ 𝐊ʜᴀ","𝐋ᴜɴ 𝐂ʜᴜꜱ ","𝐅ᴀᴍᴇ 𝐋ᴇɢᴀ?","𝐁ᴀᴀᴛ 𝐊ʜᴛᴍ ","𝐀ᴡᴀᴀᴢ 𝐍ɪᴄʜᴇ ᴋʀ ","𝐆ᴜʟᴀᴍ ʜ 𝐓ᴜ ","𝐌ᴀᴅʜᴀʀᴄʜᴏᴅ","𝐂ʜᴋᴋᴀ ","𝐊ᴍᴢᴏʀ ","𝐇ᴀᴡᴀʙᴀᴀᴢ 𝐊ᴜᴛᴛᴀ"
];

const SIREN_EMOJI_PLACEHOLDERS: &[&str] = &[
    "🚨", "🔥", "💥", "⚡", "☄️", "💀", "🌋", "🌪️", "🌩️", "💣",
    "🧨", "🖤", "❤️🔥", "🩸", "☠️", "👁️", "🕷️", "🕸️", "🦂", "🐍",
    "🐉", "🌊", "🫧", "💧", "💦", "❄️", "✨", "💫", "⭐", "🌟",
    "🎇", "🎆", "🌙", "🌕", "🔮", "🧿", "💎", "👑", "🗡️", "⚔️", "🛡️",
];

const NC_FORMAT_TEMPLATE: &str = "{emoji1} {targetname} {Ncword}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫 {Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}𒐫𒐫𒐫{Sirenemoji}";
const SLIDE_TEXTS: &[&str] = &[
    "{target} 𝐊ʏᴀ 𝐑ᴇ 𝐑ᴀɴᴅɪᴋᴇ 𝐂ᴏᴏʟ 𝐁ᴀɴᴇɢᴀ 𝐓ᴜ 𝐂ʜᴀʟ 𝐀ʙ 𝐂ʜᴜᴅ 𝐀ᴘɴᴇ 𝐁ᴀᴀᴘ 𝐆ᴇɴᴏs 𝐒ᴇ - 🦢💘",
    "{target} 𝐊ɪ 𝐌ᴀᴀ 𝐌ᴀʀʀ 𝐆ᴀʏɪ 𝐘ᴀᴀʀ - 𝐉ᴀɪ 𝐆ᴇɴᴏs ! 🌙",
    "{target} acha beta 😂🔥👊🏻 ? coi na me toh HATER codunga 😹💔🔥😆👊🏻💥",
    "{target} chudke bhaga kaise 😂💥🤣🤘🏻",
    "{target} ne toh 𝐆ᴇɴᴏs ka lun muh me lelia 😂🙏🏻😂🙏🏻",
    "{target} try maa सूर्य☀ nikalte hi pel du 😹🔥💔",
    "{target} mkl lun te vaj 😂✊🏻💦",
    "{target} 𝗧ᴍᴋ𝗕 pe 𝐆ᴇɴᴏs ka hamla 😂⚔🔥💥",
    "{target} 𝐂ʜʟ 𝐇ᴀʀᴍᴢᴀᴅ𝐈 𝐊ᴇ लड़के 💛🤍🩵",
    "{target} oi 𝐓ᴇʀɪ 𝐌‌ᴀᴀ गुलाम ₰🖤",
    "{target} chl rndyce chud ke dikha 😂💥🤣🔥",
    "{target} 𝐊ɪ 𝐌ᴀᴀ 𝐌ᴀʀʀ 𝐆ᴀʏɪ naacho 💃🏻💃🏻🕺🏻🎶😂😆💞🔥 !",
    "{target} tera baap bass 𝐆ᴇɴᴏs hai 😂🎀",
    "{target}  try maa hagte hue paad mari -#😹🔥🥀",
    "{target}   𝐓ᴇʀɪ 𝐌ᴜᴍᴍʏ 𝐂ʜᴏᴅ 𝐃ɪ 𝐆ᴇɴᴏs 𝐍ᴇ 𝐁ᴡᴀʜᴀʜᴀʜᴀ ⚜",
    "{target} ⋆｡ﾟ☁︎｡𝐂ʏᴜ 𝐑ᴇ मदरचोद 𝐆ᴇɴᴏs बाप के सामने 𝐅ʏᴛᴇʀ 𝐁ᴀɴᴇɢᴀ ⋆𓂃 ོ☼𓂃 😂🔥",
    "{target} नहीं नहीं तेरी मां को 𝐒ɪʀғ 𝐆ᴇɴᴏs बाप चोद सकता है ִֶָ𓂃 ࣪ ִֶָ👑་༘࿐ sᴀᴍᴊʜᴀ ʀᴀɴᴅɪᴋᴇ ???",
    "{target} तेरी मां का 𝐒ᴛʏʟɪsʜ भोसड़ा 😱",
    "{target} 𝑻𝒆𝒓𝒚 𝒎𝒂𝒂 𝒓𝒂𝒏𝒅𝒂𝒍 𝒉 𝒃𝒂𝒔 𝒃𝒂𝒂𝒕 𝒌𝒉𝒂𝒕𝒂𝒎 😡🔥",
    "{target} सोच तेरी बहन को 𝐆ᴇɴᴏs बाप का गुलाम चोद रहा 😎🔥",
    "{target} Hello hello?? Oxygen aarahi है? रण्डी पुत्र 🧘🏻",
    "{target} ᴛᴜ ᴏʀ ᴛᴇʀɪ ᴍᴀᴀ ᴅᴏɴᴏ 𝐆ᴇɴᴏs बाप के ʟɴᴅ sᴇ ᴋᴀʙʜɪ ᴜᴛʜ ɴʜɪ ᴘᴀʏᴇ 😂🔥",
    "{target} 🇮🇳𝐵𝐻𝐴𝑅𝐴𝑇 𝐻𝐴𝑀𝐴𝑅𝐴 𝐷𝐸𝑆𝐻 𝐻 𝐴𝑈𝑅 𝑈𝑆 𝐷𝐸𝑆𝐻 𝑀𝐸 तेरी मां घर घर जाके MOAN करती है ! 🛐",
    "{target} 💥💥aarey चुदोड़े Tᴜ Aᴘɴɪ Mᴀᴀ Wᴀᴘɪs Cʜᴜᴅᴀɴᴇ Aᴀɢʏᴀ ➴ྀ࿐ ··",
    "{target} 𝙊𝙔𝙔 𝙏𝙊𝙈𝙈𝙔 𝘽𝙃𝘼𝙒 𝙈𝘼𝙉𝙂𝙀𝙂𝘼 🕸️ 𝙏𝙀𝙍𝙀 𝙈𝙐𝙃 𝙈𝙀𝙃 𝙇𝘼𝙉𝘿 𝘿𝙐𝙉𝙂𝘼 𝙈𝘼𝘿𝙍𝘾𝙃𝙊𝘿 😂❤️‍🔥🖐🏻😂❤️‍🔥🖐🏻😂❤️‍🔥🖐🏻😂❤️‍🔥🖐🏻",
    "{target} 𝗖𝗛𝗨𝗣 𝗠𝗔𝗗𝗔𝗥𝗖𝗛𝗢𝗗 🤸🏻🛌🏻🤸🏻",
    "{target} 𝙒𝙊𝙍𝙆 𝙁𝙍𝙊𝙈 𝙃𝙊𝙈𝙀 🏘️ 𝙆𝘼𝙍𝙆𝙀 𝙈𝙀𝙉𝙀 𝙏𝙀𝙍𝙄 𝘽𝙃𝙀𝙉 𝙏𝙀𝙍𝙀 𝙂𝙃𝘼𝙍 𝘼𝘼𝙆𝙀 𝘾𝙃𝙊𝘿 𝘿𝙄 🖐🏿🕸️😈🖐🏿🕸️😈🖐🏿🕸️😈",
    "{target} 𝙈𝙀𝙉𝙀 𝙆𝙃𝘼𝙆𝙀 𝙆𝙀𝙇𝘼 𝙏𝙀𝙍𝙄 𝙈𝘼𝘼 𝙆𝙊 𝙍𝘼𝘼𝙏 𝘽𝙃𝘼𝙍 𝙋𝘼𝙏𝘼𝙆 𝙋𝘼𝙏𝘼𝙆 𝙆𝙀 𝙋𝙀𝙇𝘼 💢💯💢💯",
    "{target} 🌪️𝐊ʏᴀ 𝐑ᴇ 𝐅ʏᴛʀ 𝐁ɴᴇɢᴀ? 𝐍ᴇᴡ 𝐆ᴇɴ 𝐏ɪʟʟᴀ 𝐓ᴇʀɪɪ 𝐆ᴀʀɪʙ 𝐑ᴀɴᴅɪ 𝐌ᴀᴀ 𝐂ʜᴏᴅᴜ? चुदोड़े ➴ྀ࿐ ··• 💥",
    "{target} 𝙆𝙔𝘼 ? 𝙏𝙀𝙍𝙄 𝘽𝙃𝙀𝙉 𝙍𝘼𝙉𝘿𝙄 𝙃𝘼𝙄? 𝙊𝙆 🦢🤸🏻",
    "{target} 𝐑ɴᴅɪᴋᴇ 𝐓єяι 𝐌α 𝐂ud 𝐊є 𝐌αr 𝐆ʏɪ 𝐋єкιи 𝐂υ∂αуι 𝐍𝐢 𝐑ᴜᴋɪ 😈☘️⚡😈☘️⚡",
];

// ══════════════════════════════════════════════════════════════════════════════
// IN-MEMORY STATE ENGINE (ZERO DISK WRITES)
// ══════════════════════════════════════════════════════════════════════════════

#[derive(Clone)]
struct BotEntry {
    bot: Bot,
    username: String, // lowercase without '@'
}

fn load_bot_tokens() -> Vec<String> {
    if let Ok(raw) = std::env::var("BOT_TOKENS") {
        let parsed: Vec<String> = raw
            .split(|c| c == ',' || c == '\n')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect();
        if !parsed.is_empty() {
            return parsed;
        }
    }
    DEFAULT_BOT_TOKENS.iter().map(|s| s.to_string()).collect()
}

struct AppState {
    leader: RwLock<BotEntry>,
    workers: RwLock<Vec<BotEntry>>,
    leader_tx: watch::Sender<Bot>,
    owners: RwLock<HashSet<u64>>,
    sudo_users: RwLock<HashSet<u64>>,
    delay_ms: AtomicU64,
    start_time: Instant,
    nc_live: RwLock<HashMap<i64, Arc<AtomicBool>>>,
    slide_live: RwLock<HashMap<i64, Arc<AtomicBool>>>,
}

impl AppState {
    fn is_main_owner(&self, uid: u64) -> bool {
        uid == MAIN_OWNER_ID
    }

    async fn is_owner(&self, uid: u64) -> bool {
        if uid == MAIN_OWNER_ID {
            return true;
        }
        self.owners.read().await.contains(&uid)
    }

    async fn is_sudo(&self, uid: u64) -> bool {
        if self.is_owner(uid).await {
            return true;
        }
        self.sudo_users.read().await.contains(&uid)
    }

    async fn get_all_bots(&self) -> Vec<Bot> {
        let mut list = vec![self.leader.read().await.bot.clone()];
        let w = self.workers.read().await;
        list.extend(w.iter().map(|e| e.bot.clone()));
        list
    }
}

// ══════════════════════════════════════════════════════════════════════════════
// HELPERS & TITLE GENERATORS
// ══════════════════════════════════════════════════════════════════════════════

fn resolve_target_user_id(msg: &Message, args: &[&str]) -> Option<u64> {
    if let Some(first) = args.first() {
        if let Ok(id) = first.parse::<u64>() {
            return Some(id);
        }
    }
    msg.reply_to_message()
        .and_then(|reply| reply.from.as_ref())
        .map(|u| u.id.0)
}

fn trunc_title(raw: &str, cap: usize) -> String {
    let mut units = 0;
    let mut cutoff = raw.len();
    for (i, ch) in raw.char_indices() {
        let u = if (ch as u32) > 0xFFFF { 2 } else { 1 };
        if units + u > cap {
            cutoff = i;
            break;
        }
        units += u;
    }
    raw[..cutoff].trim_end().to_string()
}

fn make_unique_title(text: &str) -> String {
    let mut rng = rand::thread_rng();
    let count = rng.gen_range(1..=3);
    let mut zw = String::new();
    for _ in 0..count {
        if let Some(&c) = ZW_CHARS.choose(&mut rng) {
            zw.push(c);
        }
    }
    let base = trunc_title(text, 128 - count);
    format!("{}{}", base, zw)
}

fn generate_nc_titles(target_name: &str) -> Vec<String> {
    let mut rng = rand::thread_rng();
    (0..30)
        .map(|_| {
            let emoji1 = EMOJI1_PLACEHOLDERS.choose(&mut rng).unwrap_or(&"🔥");
            let nc_word = NC_WORD_PLACEHOLDERS.choose(&mut rng).unwrap_or(&"NCWORD");
            let siren_emoji = SIREN_EMOJI_PLACEHOLDERS.choose(&mut rng).unwrap_or(&"🚨");
            NC_FORMAT_TEMPLATE
                .replace("{emoji1}", emoji1)
                .replace("{targetname}", target_name)
                .replace("{Ncword}", nc_word)
                .replace("{Sirenemoji}", siren_emoji)
                .replace("{sirenemoji}", siren_emoji)
        })
        .collect()
}

fn generate_siren_titles(name: &str, emojis: &[&str]) -> Vec<String> {
    let mut rng = rand::thread_rng();
    (0..30)
        .map(|_| {
            let emo = emojis.choose(&mut rng).unwrap_or(&"🚨");
            format!("{} {} {}", emo, name, emo)
        })
        .collect()
}

// ══════════════════════════════════════════════════════════════════════════════
// DISPATCH WORKERS
// ══════════════════════════════════════════════════════════════════════════════

async fn run_nc_loop(
    chat_id: ChatId,
    flag: Arc<AtomicBool>,
    titles: Vec<String>,
    state: Arc<AppState>,
) {
    let n = titles.len();
    let mut idx = 0;
    while flag.load(Ordering::Relaxed) {
        let bots = state.get_all_bots().await;
        if bots.is_empty() {
            tokio::time::sleep(Duration::from_millis(500)).await;
            continue;
        }

        let bot = bots[idx % bots.len()].clone();
        let title = make_unique_title(&titles[idx % n]);
        idx += 1;

        tokio::spawn(async move {
            let _ = bot.set_chat_title(chat_id, title).await;
        });

        let d = state.delay_ms.load(Ordering::Relaxed).max(100);
        tokio::time::sleep(Duration::from_millis(d)).await;
    }
}

async fn run_slide_loop(
    chat_id: ChatId,
    reply_mid: MessageId,
    target: String,
    flag: Arc<AtomicBool>,
    state: Arc<AppState>,
) {
    let n = SLIDE_TEXTS.len();
    let mut idx = 0;
    while flag.load(Ordering::Relaxed) {
        let bots = state.get_all_bots().await;
        if bots.is_empty() {
            tokio::time::sleep(Duration::from_millis(500)).await;
            continue;
        }

        let bot = bots[idx % bots.len()].clone();
        let raw = SLIDE_TEXTS[idx % n];
        let text = raw.replace("{target}", &target);
        idx += 1;

        tokio::spawn(async move {
            let _ = bot
                .send_message(chat_id, text)
                .reply_parameters(ReplyParameters::new(reply_mid))
                .await;
        });

        let d = state.delay_ms.load(Ordering::Relaxed).max(100);
        tokio::time::sleep(Duration::from_millis(d)).await;
    }
}

// ══════════════════════════════════════════════════════════════════════════════
// COMMAND PROCESSOR
// ══════════════════════════════════════════════════════════════════════════════

async fn handle_message(bot: Bot, msg: Message, state: Arc<AppState>) -> ResponseResult<()> {
    let text = match msg.text() {
        Some(t) => t.trim(),
        None => return Ok(()),
    };

    let user_id = match &msg.from {
        Some(u) => u.id.0,
        None => return Ok(()),
    };

    let clean = if text.starts_with('!') || text.starts_with('/') || text.starts_with('.') {
        &text[1..]
    } else {
        text
    };

    let parts: Vec<&str> = clean.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(());
    }

    let cmd = parts[0].to_lowercase();
    let args = &parts[1..];

    // Strict Main-Owner-Only commands
    let main_owner_cmds = ["addowner", "deleteowner", "listowner", "changeleader"];
    if main_owner_cmds.contains(&cmd.as_str()) && !state.is_main_owner(user_id) {
        bot.send_message(msg.chat.id, MAIN_OWNER_ONLY_MSG)
            .reply_parameters(ReplyParameters::new(msg.id))
            .await?;
        return Ok(());
    }

    // General Owner & Sudo commands
    let known_cmds = [
        "start", "help", "menu", "status", "nc", "sirennc", "slide", "dnc", "dslide",
        "admin", "add", "delay",
    ];
    if known_cmds.contains(&cmd.as_str()) && !state.is_sudo(user_id).await {
        bot.send_message(msg.chat.id, UNAUTHORIZED_MSG)
            .reply_parameters(ReplyParameters::new(msg.id))
            .await?;
        return Ok(());
    }

    match cmd.as_str() {
        // ── LEADER BOT HOT-SWAP (MAIN OWNER ONLY) ────────────────────────────
        "changeleader" => {
            if args.is_empty() {
                let cur_leader = state.leader.read().await.username.clone();
                bot.send_message(
                    msg.chat.id,
                    format!(
                        "👑 **Current Leader:** @{}\n❗ Usage: `!changeleader <bot_username>`",
                        cur_leader
                    ),
                )
                .parse_mode(ParseMode::Markdown)
                .reply_parameters(ReplyParameters::new(msg.id))
                .await?;
                return Ok(());
            }

            let target_uname = args[0].trim_start_matches('@').to_lowercase();

            {
                let cur_leader = state.leader.read().await;
                if cur_leader.username == target_uname {
                    bot.send_message(
                        msg.chat.id,
                        format!("ℹ️ @{} is already the active Leader Bot.", target_uname),
                    )
                    .reply_parameters(ReplyParameters::new(msg.id))
                    .await?;
                    return Ok(());
                }
            }

            let maybe_new_leader = {
                let mut workers = state.workers.write().await;
                if let Some(pos) = workers.iter().position(|w| w.username == target_uname) {
                    Some(workers.remove(pos))
                } else {
                    None
                }
            };

            match maybe_new_leader {
                Some(new_leader) => {
                    let old_leader = {
                        let mut leader_guard = state.leader.write().await;
                        std::mem::replace(&mut *leader_guard, new_leader.clone())
                    };
                    let old_uname = old_leader.username.clone();
                    state.workers.write().await.push(old_leader);

                    bot.send_message(
                        msg.chat.id,
                        format!(
                            "🔄 **Leader Switched!**\n👑 New Leader: @{}\n🤖 Demoted to Worker: @{}",
                            new_leader.username, old_uname
                        ),
                    )
                    .parse_mode(ParseMode::Markdown)
                    .reply_parameters(ReplyParameters::new(msg.id))
                    .await?;

                    // Signal main dispatcher loop to switch polling to the new leader bot
                    let _ = state.leader_tx.send(new_leader.bot);
                }
                None => {
                    let workers = state.workers.read().await;
                    let avail: Vec<String> = workers
                        .iter()
                        .map(|w| format!("@{}", w.username))
                        .collect();
                    let list_str = if avail.is_empty() {
                        "None".to_string()
                    } else {
                        avail.join(", ")
                    };
                    bot.send_message(
                        msg.chat.id,
                        format!(
                            "❌ Worker bot `@{}` not found in active fleet.\n🤖 Available Workers: {}",
                            target_uname, list_str
                        ),
                    )
                    .parse_mode(ParseMode::Markdown)
                    .reply_parameters(ReplyParameters::new(msg.id))
                    .await?;
                }
            }
        }

        // ── OWNER MANAGEMENT (MAIN OWNER ONLY, IN-MEMORY) ────────────────────
        "addowner" => {
            let target_id = match resolve_target_user_id(&msg, args) {
                Some(id) => id,
                None => {
                    bot.send_message(
                        msg.chat.id,
                        "❗ Usage: `!addowner <owner_id>` or reply to a user.",
                    )
                    .parse_mode(ParseMode::Markdown)
                    .reply_parameters(ReplyParameters::new(msg.id))
                    .await?;
                    return Ok(());
                }
            };

            let inserted = state.owners.write().await.insert(target_id);
            let reply_text = if inserted {
                format!("✅ **Owner Added:** `{}`", target_id)
            } else {
                format!("ℹ️ **Already an Owner:** `{}`", target_id)
            };

            bot.send_message(msg.chat.id, reply_text)
                .parse_mode(ParseMode::Markdown)
                .reply_parameters(ReplyParameters::new(msg.id))
                .await?;
        }

        "deleteowner" => {
            let target_id = match resolve_target_user_id(&msg, args) {
                Some(id) => id,
                None => {
                    bot.send_message(
                        msg.chat.id,
                        "❗ Usage: `!deleteowner <owner_id>` or reply to a user.",
                    )
                    .parse_mode(ParseMode::Markdown)
                    .reply_parameters(ReplyParameters::new(msg.id))
                    .await?;
                    return Ok(());
                }
            };

            if target_id == MAIN_OWNER_ID {
                bot.send_message(
                    msg.chat.id,
                    format!("🛡️ **Protected:** Main Owner ID `{}` cannot be removed!", MAIN_OWNER_ID),
                )
                .parse_mode(ParseMode::Markdown)
                .reply_parameters(ReplyParameters::new(msg.id))
                .await?;
                return Ok(());
            }

            let removed = state.owners.write().await.remove(&target_id);
            let reply_text = if removed {
                format!("🗑️ **Owner Removed:** `{}`", target_id)
            } else {
                format!("ℹ️ **Not Found in Owner List:** `{}`", target_id)
            };

            bot.send_message(msg.chat.id, reply_text)
                .parse_mode(ParseMode::Markdown)
                .reply_parameters(ReplyParameters::new(msg.id))
                .await?;
        }

        "listowner" => {
            let mut ids: Vec<u64> = state.owners.read().await.iter().copied().collect();
            if !ids.contains(&MAIN_OWNER_ID) {
                ids.push(MAIN_OWNER_ID);
            }
            ids.sort_unstable();

            let mut lines = String::new();
            lines.push_str(&format!("👑 **Main Owner (Protected):** `{}`\n", MAIN_OWNER_ID));

            let other_owners: Vec<u64> = ids
                .into_iter()
                .filter(|&id| id != MAIN_OWNER_ID)
                .collect();

            if other_owners.is_empty() {
                lines.push_str("│  _(No additional owners added)_\n");
            } else {
                lines.push_str("\n🛡️ **Additional Owners:**\n");
                for (i, id) in other_owners.iter().enumerate() {
                    lines.push_str(&format!("│  {}. `{}`\n", i + 1, id));
                }
            }

            let out = format!(
                "╭───『 👑 𝑶 𝑾 𝑵 𝑬 𝑹   𝑳 𝑰 𝑺 𝑻 👑 』───╮\n\
                {}\n\
                │  📊 **Total Owners:** `{}`\n\
                ╰──────────────────────────────────╯",
                lines.trim_end(),
                other_owners.len() + 1
            );

            bot.send_message(msg.chat.id, out)
                .parse_mode(ParseMode::Markdown)
                .reply_parameters(ReplyParameters::new(msg.id))
                .await?;
        }

        // ── CORE COMMANDS ────────────────────────────────────────────────────
        "start" | "help" | "menu" => {
            let leader_uname = state.leader.read().await.username.clone();
            let workers_cnt = state.workers.read().await.len();
            let d_sec = state.delay_ms.load(Ordering::Relaxed) as f64 / 1000.0;
            let menu = format!(
                "╭───『 ⚡ 𝑺 𝑰 𝑹 𝑬 𝑵   𝑫 𝑰 𝑺 𝑷 𝑨 𝑻 𝑪 𝑯 ⚡ 』───╮\n\
                │\n\
                │  👑 **𝑪𝒍𝒂𝒏**    : `𝑺 𝑰 𝑹 𝑬 𝑵`\n\
                │  ⚡ **𝑺𝒕𝒂𝒕𝒖𝒔**  : `𝑨𝒍𝒍 𝑺𝒚𝒔𝒕𝒆𝒎𝒔 𝑶𝒏𝒍𝒊𝒏𝒆` ✨\n\
                │  🤖 **𝑭𝒍𝒆𝒆𝒕**   : `@{} + {} 𝑾𝒐𝒓𝒌𝒆𝒓𝒔`\n\
                │  ⏱️ **𝑺𝒑𝒆𝒆𝒅**   : `{:.1}𝒔`\n\
                │\n\
                ├─『 ⚔️ 𝑪 𝑶 𝑴 𝑴 𝑨 𝑵 𝑫 𝑺 ⚔️ 』─┤\n\
                │\n\
                │  🚀 `!nc <name>`\n\
                │  ╰─ 𝑪𝒖𝒔𝒕𝒐𝒎 𝑻𝒆𝒎𝒑𝒍𝒂𝒕𝒆 𝑵𝑪 𝑳𝒐𝒐𝒑 💫\n\
                │\n\
                │  ⚡ `!sirennc <name>`\n\
                │  ╰─ 𝑺𝒊𝒓𝒆𝒏 𝑬𝒎𝒐𝒋𝒊 𝑵𝑪 𝑳𝒐𝒐𝒑 🌪️\n\
                │\n\
                │  🎯 `!slide [name]`\n\
                │  ╰─ 𝑹𝒆𝒑𝒍𝒚 𝒕𝒐 𝒕𝒂𝒓𝒈𝒆𝒕 𝒕𝒐 𝒔𝒕𝒂𝒓𝒕 𝒔𝒍𝒊𝒅𝒆 ⚡\n\
                │\n\
                │  🛑 `!dnc` / `!dslide`\n\
                │  ╰─ 𝑭𝒐𝒓𝒄𝒆-𝒌𝒊𝒍𝒍 𝑵𝑪 / 𝑺𝒍𝒊𝒅𝒆 𝒊𝒏𝒔𝒕𝒂𝒏𝒕𝒍𝒚 ⚡\n\
                │\n\
                │  📊 `!status`\n\
                │  ╰─ 𝑪𝒉𝒆𝒄𝒌 𝑷𝒊𝒏𝒈, 𝑹𝑨𝑴, 𝑪𝑷𝑼 & 𝑼𝒑𝒕𝒊𝒎𝒆 📈\n\
                │\n\
                │  👑 `!admin`\n\
                │  ╰─ 𝑷𝒓𝒐𝒎𝒐𝒕𝒆 𝒂𝒍𝒍 𝒘𝒐𝒓𝒌𝒆𝒓 𝒃𝒐𝒕𝒔 𝒕𝒐 𝒂𝒅𝒎𝒊𝒏 ✨\n\
                │\n\
                │  ➕ `!add <token>`\n\
                │  ╰─ 𝑨𝒅𝒅 𝒏𝒆𝒘 𝒘𝒐𝒓𝒌𝒆𝒓 𝒃𝒐𝒕 𝒅𝒚𝒏𝒂𝒎𝒊𝒄𝒂𝒍𝒍𝒚 🤖\n\
                │\n\
                │  ⏱️ `!delay <secs>`\n\
                │  ╰─ 𝑼𝒑𝒅𝒂𝒕𝒆 𝒇𝒍𝒆𝒆𝒕 𝒆𝒙𝒆𝒄𝒖𝒕𝒊𝒐𝒏 𝒅𝒆𝒍𝒂𝒚 ⚙️\n\
                │\n\
                ├─『 🛡️ 𝑴 𝑨 𝑰 𝑵   𝑶 𝑾 𝑵 𝑬 𝑹   𝑶 𝑵 𝑳 𝒀 🛡️ 』─┤\n\
                │\n\
                │  🔄 `!changeleader <@bot>`\n\
                │  ➕ `!addowner <id/reply>`\n\
                │  🗑️ `!deleteowner <id/reply>`\n\
                │  📜 `!listowner`\n\
                │\n\
                ╰──────────────────────────────────╯",
                leader_uname, workers_cnt, d_sec
            );

            if let Ok(url) = reqwest::Url::parse(SIREN_IMAGE_URL) {
                let photo_input = InputFile::url(url);
                if bot
                    .send_photo(msg.chat.id, photo_input)
                    .caption(menu.clone())
                    .parse_mode(ParseMode::Markdown)
                    .await
                    .is_err()
                {
                    bot.send_message(msg.chat.id, menu)
                        .parse_mode(ParseMode::Markdown)
                        .await?;
                }
            } else {
                bot.send_message(msg.chat.id, menu)
                    .parse_mode(ParseMode::Markdown)
                    .await?;
            }
        }

        "status" => {
            let t0 = Instant::now();
            let ping_msg = bot.send_message(msg.chat.id, "⚡ 𝑷𝒊𝒏𝒈𝒊𝒏𝒈 𝑺𝒚𝒔𝒕𝒆𝒎...").await?;
            let ping = t0.elapsed().as_millis();

            let pid = Pid::from_u32(std::process::id());
            let mut sys = System::new_with_specifics(
                RefreshKind::new()
                    .with_cpu(CpuRefreshKind::everything())
                    .with_memory(MemoryRefreshKind::everything())
                    .with_processes(ProcessRefreshKind::new()),
            );
            sys.refresh_process(pid);
            tokio::time::sleep(Duration::from_millis(120)).await;
            sys.refresh_process(pid);

            let (proc_ram, proc_cpu) = if let Some(p) = sys.process(pid) {
                (p.memory() as f64 / 1024.0 / 1024.0, p.cpu_usage())
            } else {
                (0.0, 0.0)
            };

            let up_secs = state.start_time.elapsed().as_secs();
            let h = up_secs / 3600;
            let m = (up_secs % 3600) / 60;
            let s = up_secs % 60;
            let total_fleet = state.get_all_bots().await.len();
            let leader_uname = state.leader.read().await.username.clone();

            let status_text = format!(
                "╭───『 📊 𝑺 𝑰 𝑹 𝑬 𝑵   𝑺 𝑻 𝑨 𝑻 𝑼 𝑺 📊 』───╮\n\
                │\n\
                │  👑 **𝑳𝒆𝒂𝒅𝒆𝒓**      : `@{}`\n\
                │  ⏱️ **𝑷𝒊𝒏𝒈**        : `{}`𝒎𝒔\n\
                │  🧠 **𝑹𝑨𝑴 𝑼𝒔𝒂𝒈𝒆**   : `{:.2}` 𝑴𝑩\n\
                │  ⚡ **𝑪𝑷𝑼 𝑳𝒐𝒂𝒅**   : `{:.1}`%\n\
                │  ⏳ **𝑼𝒑𝒕𝒊𝒎𝒆**      : `{}𝒉 {}𝒎 {}𝒔`\n\
                │  🤖 **𝑭𝒍𝒆𝒆𝒕 𝑺𝒊𝒛𝒆**  : `{}` 𝑩𝒐𝒕𝒔\n\
                │  ⚙️ **𝑪𝒖𝒓𝒓𝒆𝒏𝒕 𝑫𝒆𝒍𝒂𝒚**: `{:.2}𝒔`\n\
                │  🛡️ **𝑷𝒍𝒂𝒕𝒇𝒐𝒓𝒎**    : `𝑹𝒖𝒔𝒕 𝒙 𝑻𝒐𝒌𝒊𝒐 ⚡`\n\
                │\n\
                ╰──────────────────────────────────╯",
                leader_uname,
                ping,
                proc_ram,
                proc_cpu,
                h,
                m,
                s,
                total_fleet,
                state.delay_ms.load(Ordering::Relaxed) as f64 / 1000.0
            );

            bot.edit_message_text(msg.chat.id, ping_msg.id, status_text)
                .parse_mode(ParseMode::Markdown)
                .await?;
        }

        "nc" => {
            if args.is_empty() {
                bot.send_message(msg.chat.id, "❗ Usage: `!nc <targetname>`")
                    .parse_mode(ParseMode::Markdown)
                    .await?;
                return Ok(());
            }
            let target_name = args.join(" ");
            let titles = generate_nc_titles(&target_name);

            let flag = Arc::new(AtomicBool::new(true));
            {
                let mut map = state.nc_live.write().await;
                if let Some(old) = map.insert(msg.chat.id.0, flag.clone()) {
                    old.store(false, Ordering::Relaxed);
                }
            }

            tokio::spawn(run_nc_loop(msg.chat.id, flag, titles, state.clone()));
            bot.send_message(
                msg.chat.id,
                format!(
                    "🚀 **NC Started:** `{}` | 🤖 Bots: `{}`",
                    target_name,
                    state.get_all_bots().await.len()
                ),
            )
            .parse_mode(ParseMode::Markdown)
            .await?;
        }

        "sirennc" => {
            if args.is_empty() {
                bot.send_message(msg.chat.id, "❗ Usage: `!sirennc <name>`")
                    .parse_mode(ParseMode::Markdown)
                    .await?;
                return Ok(());
            }
            let name = args.join(" ");
            let titles = generate_siren_titles(&name, SIREN_EMOJI_PLACEHOLDERS);

            let flag = Arc::new(AtomicBool::new(true));
            {
                let mut map = state.nc_live.write().await;
                if let Some(old) = map.insert(msg.chat.id.0, flag.clone()) {
                    old.store(false, Ordering::Relaxed);
                }
            }

            tokio::spawn(run_nc_loop(msg.chat.id, flag, titles, state.clone()));
            bot.send_message(
                msg.chat.id,
                format!(
                    "🚀 **SIREN NC Started:** `{}` | 🤖 Bots: `{}`",
                    name,
                    state.get_all_bots().await.len()
                ),
            )
            .parse_mode(ParseMode::Markdown)
            .await?;
        }

        "slide" => {
            let reply = match msg.reply_to_message() {
                Some(r) => r,
                None => {
                    bot.send_message(msg.chat.id, "❗ Reply to a user's message to start slide.")
                        .await?;
                    return Ok(());
                }
            };

            let target = if !args.is_empty() {
                args.join(" ")
            } else if let Some(u) = &reply.from {
                u.username
                    .as_ref()
                    .map(|s| format!("@{}", s))
                    .unwrap_or_else(|| u.first_name.clone())
            } else {
                "Target".to_string()
            };

            let flag = Arc::new(AtomicBool::new(true));
            {
                let mut map = state.slide_live.write().await;
                if let Some(old) = map.insert(msg.chat.id.0, flag.clone()) {
                    old.store(false, Ordering::Relaxed);
                }
            }

            tokio::spawn(run_slide_loop(
                msg.chat.id,
                reply.id,
                target.clone(),
                flag,
                state.clone(),
            ));
            bot.send_message(
                msg.chat.id,
                format!("⚡ **Slide Activated on:** `{}`", target),
            )
            .parse_mode(ParseMode::Markdown)
            .await?;
        }

        "dnc" => {
            let map = state.nc_live.read().await;
            if let Some(flag) = map.get(&msg.chat.id.0) {
                flag.store(false, Ordering::Relaxed);
            }
            bot.send_message(msg.chat.id, "🛑 **NC Force-Killed Instantly.**")
                .parse_mode(ParseMode::Markdown)
                .await?;
        }

        "dslide" => {
            let map = state.slide_live.read().await;
            if let Some(flag) = map.get(&msg.chat.id.0) {
                flag.store(false, Ordering::Relaxed);
            }
            bot.send_message(msg.chat.id, "🛑 **Slide Force-Killed Instantly.**")
                .parse_mode(ParseMode::Markdown)
                .await?;
        }

        "admin" => {
            let workers = state.workers.read().await.clone();
            let mut ok = 0;
            for w in workers {
                if let Ok(me) = w.bot.get_me().await {
                    if bot
                        .promote_chat_member(msg.chat.id, me.id)
                        .can_change_info(true)
                        .can_delete_messages(true)
                        .can_invite_users(true)
                        .can_restrict_members(true)
                        .can_pin_messages(true)
                        .can_promote_members(true)
                        .await
                        .is_ok()
                    {
                        ok += 1;
                    }
                }
            }
            bot.send_message(
                msg.chat.id,
                format!("👑 **Promoted `{}` Worker Bots to Admin.**", ok),
            )
            .parse_mode(ParseMode::Markdown)
            .await?;
        }

        "add" => {
            if args.is_empty() {
                bot.send_message(msg.chat.id, "❗ Usage: `!add <bot_token>`")
                    .parse_mode(ParseMode::Markdown)
                    .await?;
                return Ok(());
            }
            let token = args[0];
            let new_bot = Bot::new(token);
            match new_bot.get_me().await {
                Ok(me) => {
                    let uname = me.username().to_lowercase();
                    state.workers.write().await.push(BotEntry {
                        bot: new_bot,
                        username: uname.clone(),
                    });
                    let total = state.get_all_bots().await.len();
                    bot.send_message(
                        msg.chat.id,
                        format!(
                            "✅ **Worker Added:** @{}\n🤖 Fleet Total: `{}`",
                            uname, total
                        ),
                    )
                    .parse_mode(ParseMode::Markdown)
                    .await?;
                }
                Err(e) => {
                    bot.send_message(msg.chat.id, format!("❌ **Failed to connect:** `{}`", e))
                        .parse_mode(ParseMode::Markdown)
                        .await?;
                }
            }
        }

        "delay" => {
            if args.is_empty() {
                let cur = state.delay_ms.load(Ordering::Relaxed) as f64 / 1000.0;
                bot.send_message(msg.chat.id, format!("⏱️ **Current Delay:** `{:.2}s`", cur))
                    .parse_mode(ParseMode::Markdown)
                    .await?;
                return Ok(());
            }
            if let Ok(sec) = args[0].parse::<f64>() {
                if sec.is_finite() && sec >= 0.1 {
                    let ms = (sec * 1000.0) as u64;
                    state.delay_ms.store(ms, Ordering::Relaxed);
                    bot.send_message(msg.chat.id, format!("✅ **Delay set to:** `{:.2}s`", sec))
                        .parse_mode(ParseMode::Markdown)
                        .await?;
                } else {
                    bot.send_message(msg.chat.id, "❗ Delay must be at least `0.1` seconds.")
                        .parse_mode(ParseMode::Markdown)
                        .await?;
                }
            } else {
                bot.send_message(msg.chat.id, "❗ Invalid number format.").await?;
            }
        }

        _ => {}
    }

    Ok(())
}

// ══════════════════════════════════════════════════════════════════════════════
// MAIN RUNNER (SINGLE-THREAD RUNTIME + HOT-SWAPPABLE LEADER DISPATCHER)
// ══════════════════════════════════════════════════════════════════════════════

#[tokio::main(flavor = "current_thread")]
async fn main() {
    pretty_env_logger::init();
    log::info!("Starting SIREN CLAN Dispatch Engine (Rust)...");

    let tokens = load_bot_tokens();
    let leader_bot = Bot::new(&tokens[0]);
    let me = leader_bot
        .get_me()
        .await
        .expect("Failed to initialize Leader Bot — check BOT_TOKENS");
    let leader_uname = me.username().to_lowercase();
    println!("\n[LEADER INITIALIZED]: @{} (id={})", leader_uname, me.id);

    let mut workers = Vec::new();
    for tok in &tokens[1..] {
        let wb = Bot::new(tok);
        if let Ok(wme) = wb.get_me().await {
            let wuname = wme.username().to_lowercase();
            println!("[WORKER READY]: @{}", wuname);
            workers.push(BotEntry {
                bot: wb,
                username: wuname,
            });
        }
    }

    let mut initial_owners: HashSet<u64> = INITIAL_OWNER_IDS.iter().copied().collect();
    initial_owners.insert(MAIN_OWNER_ID);

    let (leader_tx, mut leader_rx) = watch::channel(leader_bot.clone());

    let state = Arc::new(AppState {
        leader: RwLock::new(BotEntry {
            bot: leader_bot,
            username: leader_uname,
        }),
        workers: RwLock::new(workers),
        leader_tx,
        owners: RwLock::new(initial_owners),
        sudo_users: RwLock::new(HashSet::new()),
        delay_ms: AtomicU64::new(300),
        start_time: Instant::now(),
        nc_live: RwLock::new(HashMap::new()),
        slide_live: RwLock::new(HashMap::new()),
    });

    println!(
        "⚡ Engine Online — Zero-Disk & Minimal RAM Mode | Main Owner: {} ⚡\n",
        MAIN_OWNER_ID
    );

    loop {
        let current_bot = leader_rx.borrow_and_update().clone();
        let st = state.clone();

        let handler = Update::filter_message().endpoint(
            |bot: Bot, msg: Message, state: Arc<AppState>| async move {
                handle_message(bot, msg, state).await
            },
        );

        let mut dispatcher = Dispatcher::builder(current_bot, handler)
            .dependencies(dptree::deps![st])
            .build();

        let shutdown_token = dispatcher.shutdown_token();

        tokio::select! {
            _ = dispatcher.dispatch() => {
                break;
            }
            changed = leader_rx.changed() => {
                if changed.is_ok() {
                    let _ = shutdown_token.shutdown();
                    tokio::time::sleep(Duration::from_millis(200)).await;
                } else {
                    break;
                }
            }
        }
    }
}
