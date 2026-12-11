<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/icon-dark.png" />
    <img src=".github/assets/icon-light.png" alt="Nimbra" width="128" height="128" />
  </picture>

  <h1>Nimbra</h1>

  <p>
    <strong>English</strong> ·
    <a href="docs/readme/README.es.md">Español</a> ·
    <a href="docs/readme/README.de.md">Deutsch</a> ·
    <a href="docs/readme/README.fr.md">Français</a> ·
    <a href="docs/readme/README.pt-BR.md">Português (Brasil)</a> ·
    <a href="docs/readme/README.ru.md">Русский</a> ·
    <a href="docs/readme/README.ja.md">日本語</a> ·
    <a href="docs/readme/README.zh-Hans.md">简体中文</a> ·
    <a href="docs/readme/README.md">More</a>
  </p>

  <p><strong>Blazing fast mail. No bloat.</strong></p>

  <p>
    A native email client for macOS, Windows and Linux, written in Rust and drawn on the GPU with GPUI.<br />
    Every action is one key, your mail stays on your computer, and there is nothing in it you didn’t ask for.
  </p>

  <p>
    <a href="#features">Features</a> ·
    <a href="#install">Install</a> ·
    <a href="#keys">Keys</a> ·
    <a href="#privacy">Privacy</a>
  </p>
</div>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset=".github/assets/showcase-dark.png" />
    <img src=".github/assets/showcase-light.png" alt="Nimbra's window: the sidebar with the split inbox, mailboxes and labels, the thread list, and an open email." width="100%" />
  </picture>
</p>

## Features

- **Fast by nature.** Native Rust drawn on the GPU, no Electron. It opens straight into your mail.
- **One key for everything.** `E` done, `H` snooze, `R` reply, `/` search, and `⌘K` finds any action.
- **Every account in one inbox.** Gmail, Microsoft, IMAP and JMAP, with one search across them all.
- **Split inbox.** Gmail's Primary, Updates, Promotions and Social, each with its own count.
- **Snooze and reminders,** undo send and send later, on every account.
- **Your mail stays on your computer,** encrypted, and works offline.
- **Light and dark,** with emails darkened to match.
- **Speaks your language,** following your system's.

## Accounts

| Account | How Nimbra connects |
| --- | --- |
| Gmail, Google Workspace | IMAP and SMTP with an app password while Google reviews Nimbra; accounts that signed in with Google before keep the Gmail API |
| Outlook.com, Hotmail, Microsoft 365 | IMAP and SMTP, signed in with Microsoft (OAuth, XOAUTH2) |
| Fastmail, Stalwart, any JMAP server | JMAP, with an API token or the password |
| iCloud, Yahoo, Zoho, any other | IMAP and SMTP, with the password or an app password |

New mail arrives at once where the server supports it (IMAP IDLE, JMAP push), and only what changed is fetched (CONDSTORE). Passwords and sign-ins stay in your system's keychain. Not supported yet: POP3, and Exchange servers over EWS or ActiveSync.

## Install

[View all releases](../../releases)

| Platform | Download | Run |
|----------|----------|-----|
| **Windows x64** | [Nimbra-x64.7z](../../releases) | Run installer → launch Nimbra |
| **Linux x64** | [Nimbra-Linux-x64.run](../../releases) | `chmod +x` → run installer |
| **macOS** | [Nimbra.dmg](../../releases) | Open DMG → drag to Applications |

Windows may warn about an unknown publisher: choose **More info**, then **Run anyway**.

Nimbra updates itself on all three. It is in alpha: expect rough edges.

## Keys

| Key | Action |
| --- | --- |
| `J` / `K` | Next / previous thread |
| `E` | Mark done |
| `H` | Snooze |
| `R` / `C` | Reply / new message |
| `/` | Search |
| `⌘K` | Any action, by typing |
| `?` | Every shortcut |

Every key can be changed in **Settings › Shortcuts**.

## Privacy

- **No Nimbra server.** Nimbra talks straight to your mail servers.
- **Encrypted at rest,** with sign-ins and the key in the Keychain (Credential Manager on Windows, the login keyring on Linux).
- **Locked-down email:** no scripts, nothing remote but images, and in the reader, images only when you ask.
- **Anonymous usage counts only:** how many computers open Nimbra each day, with the app and system version. Nothing about you or your mail. Turn it off in **Settings › Privacy & Security**.

## License

MIT
