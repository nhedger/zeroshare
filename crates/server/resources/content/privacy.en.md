<!--
Shown at /privacy to everyone but French visitors, where this comment and any other raw HTML are left
out. It translates the French version, which is authoritative: change that first, then this one. The
page has its own title.
-->

_Last updated: December 10, 2026_

_This is a translation. The French version is authoritative: where they differ, it applies. To read it, choose Français at the bottom of the page._

zeroshare.app ("zeroshare", "we") lets you send files with a link, and receive files through a dropbox. It's built so that we can't read what you send. This policy explains what we can see, what we keep, for how long, and who helps us run the service.

**Who's responsible:** zeroshare.app is run by Nicolas Hedger. Contact: [nicolas@hedger.ch](mailto:nicolas@hedger.ch).

## The short version

- Your files and their names are encrypted on your device before they're uploaded. The key is in the part of the link after `#`, which your browser never sends to us. We can't open your files.
- We see what we need to run the service: how big a share is, when it expires, how often it's downloaded, the IP addresses that connect to us, and the one each share was uploaded from.
- Shares and dropboxes are deleted automatically, a few hours after they expire.
- If someone reports a share, they give us its full link, key included. Our administrators can then see that share.
- You don't need an account to send files. If you create one, we keep your email address and sign-in details until you delete it.
- No ads, no analytics, no tracking across sites, and we don't sell data.

## What we can't see

- The contents of your files.
- File and folder names, and the size of each file.
- The link's key, or the passphrase if you set one, unless someone who has them reports the share to us (see below).

Encryption and decryption happen in your browser or in the `zs` command-line client. The web pages are code that our server sends you, so you're trusting us to send honest code. The command-line client doesn't have that weakness.

## What we collect and why

### When you send or receive files

For each share we store:

- its total encrypted size, its expiry, its download limit, and how many times it was downloaded;
- the encrypted list of files (we can see its length, not its contents);
- fingerprints (hashes) of the tokens that let someone download or delete it, never the tokens themselves;
- **its title, if you give one. Titles aren't encrypted**: we store them and show them to anyone with the link. The page warns you where you type one;
- which account sent it, if you were signed in;
- the IP address it was uploaded from, which only our administrators see;
- your email address, if you ask to hear when it's downloaded. We use it only for that, at most once an hour, in the language you sent the share in, and send nothing to it until you confirm it with the link we email you, unless it's your account's own. We keep it until the share is deleted.

We use this to deliver, limit and delete shares, and the IP address to deal with abuse and reports about it.

### When you create a dropbox

We store its public key, fingerprints of its upload and owner tokens, its expiry, its title if you give one (not encrypted, shown to people who send to it), and which account created it, if any.

If you give an email address, we use it only to tell you when files arrive, at most once an hour, in the language you created the dropbox in. We send nothing to it until you confirm it with the link we email you, unless it's your account's own.

### When you report a share

The abuse form asks for the share's full link, key included, and its passphrase if it has one: without them, nobody can see what's reported, and we don't act on someone's word alone. We store the link, the passphrase, your description and your email address if you give one; only our administrators can see them. For a copyright report, we also store who holds the rights, whether you're that holder or act for them, and which work is concerned, and your email address is required.

We also keep which share was reported, the category you chose, the date, and the email address of the account that sent the share, if any, so that we can act even if the account is deleted in the meantime.

Once the report is dealt with, we delete the link, the passphrase, your description, your email address and the copyright details. We keep only the category, the dates, and what we knew about the share.

Our administrators open the reported share to check what's in it. If it breaks the law, we may hold it as evidence, which stops all downloads and its automatic deletion, and report it to the authorities with its link and what we know about it.

A share reported as child sexual abuse material, we don't open: we hold it, suspend the account that sent it without notice, if any, and systematically forward the report to the Swiss Federal Office of Police (fedpol), which checks the content. We give them the link, the passphrase, the report's date and description, what we know about the share, and the email address of the account that sent it. If fedpol finds nothing illegal, we release the share and lift the suspension. We get an email for each report, without its content.

### When you have an account

- **Your email address**, and when it was verified.
- **If you sign in with Google, GitHub, Microsoft or Infomaniak**: your name, the provider's identifier for you, and your profile picture's address, as the provider gives them to us. We ask only for your basic profile and email address.
- **If you sign in by email**: a one-time link and code, stored as fingerprints and deleted within about an hour and a half of being sent.
- **Command-line tokens**: each token's name, a fingerprint of it, and when it was last used. Tokens made by `zs login` are named after your computer, such as "zs on Taylors-MacBook".
- **Your history**: the shares and dropboxes you made while signed in, so you can find and delete them.

We use these to sign you in, to let you send with higher limits where they apply, and to show you your history.

### Every time you connect

Like any website, our hosting receives your IP address, your browser's user agent, the page or API address you request, and the time. We use them to run the service, limit abuse (for example, too many sign-in attempts), and fix problems. Our hosting providers keep these logs for a limited time, then delete them. We don't use them to profile you.

### In your browser

- **History of what you sent**: the web client keeps a list of your recent sends in your browser's local storage, with each link (key included) and the first few file names, and the links of the dropboxes you create or open there, keys included, so your account page can open them. None of this leaves your browser. You can clear it from the History page, or by clearing your browser's data.
- **Cookies**:
  - a session cookie, to keep you signed in and protect forms;
  - a `locale` cookie, if you choose a language.

  These are all needed for the service to work. We don't use advertising or analytics cookies.

## How long we keep it

| What | How long |
| --- | --- |
| Shares, their files, titles and the IP address they were uploaded from | Until they expire, run out of downloads, or you delete them, then up to about 7 hours more until the hourly clean-up removes them |
| Uploads that were never finished | About 24 hours |
| Dropboxes, with everything sent to them | Until they expire or you delete them, then up to about 7 hours more |
| Email sign-in links and codes | About 15 minutes, deleted within the following hour |
| Command-line sign-in requests | About 10 minutes, deleted within the following hour |
| Your account, its tokens and history | Until you delete your account |
| A report's link, passphrase and what the reporter wrote | Until the report is dealt with |
| The rest of a report: category, dates, the share and account concerned | As long as it's needed to deal with the reported abuse, or any proceedings that follow |
| Shares held after a report | Until the authorities no longer need them, then deleted |
| Database backups | Overwritten daily: deleted data may remain in a backup for up to about a day |

Clearing your history on your account page hides it from the list, but the shares stay until they expire. To remove them sooner, delete them, or delete your account.

**Deleting your account** immediately deletes it, its tokens, every share it sent, and its dropboxes with everything in them.

Files already downloaded are out of our reach: deleting a share can't remove copies that people saved.

## Who helps us run the service

We share data only with the providers below, and only what they need to do their job.

| Provider | What for | Where |
| --- | --- | --- |
| Laravel Cloud (Laravel Holdings Inc.) | Hosting the application and its database | AWS Frankfurt, Germany (eu-central-1) |
| Cloudflare, Inc. | Storing the encrypted files (R2), and the network in front of the site | Files stored in the EU; the network operates worldwide |
| Resend (Plus Five Five, Inc.) | Sending sign-in, download and dropbox emails | Ireland (eu-west-1) |
| Google, GitHub, Microsoft, Infomaniak | Signing you in, only if you choose them | Under their own privacy policies |
| Gravatar (Automattic Inc.) | Your profile picture if your provider didn't give us one: your browser asks Gravatar for the picture by a fingerprint (hash) of your email address | United States |
| GitHub, Inc. | Downloading the `zs` command-line client from GitHub Releases | United States |

We'll disclose data if the law requires us to. Because files are encrypted with keys we don't have, we can't hand over their contents. The one exception is a share reported to us with its full link, whose link we can pass on to the authorities, and always do when it is reported as child sexual abuse material.

## Your rights

You can ask us to tell you what we hold about you, correct it, delete it, or give you a copy, and you can object to how we use it. Most of this you can do yourself: your account page shows your tokens and history, and lets you delete your account. For anything else, write to [nicolas@hedger.ch](mailto:nicolas@hedger.ch).

You can also complain to your data protection authority: in Switzerland, the Federal Data Protection and Information Commissioner (FDPIC); in the EU, the authority where you live.

## Legal bases (EU users)

- **Running the service you asked for** (sending, receiving, your account): performance of a contract.
- **Security and abuse prevention**, logs, the IP address each share was uploaded from, and bot protection: our legitimate interest in keeping the service safe.
- **Download and dropbox notification emails**: your request, when you give and confirm an address.
- **Reports**, and what we pass on to the authorities: our legitimate interest in fighting abuse, and our legal obligations.

## Children

zeroshare isn't meant for children under 16. Don't create an account if you're younger.

## Changes

If we change this policy, we'll update the date at the top. If a change matters, such as a new provider that receives your data, we'll say so on the site before it takes effect.
