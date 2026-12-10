<h3 align="center"><picture><source media="(prefers-color-scheme: dark)" srcset="website/public/logo-dark.svg"><img src="website/public/logo.svg" alt="" height="28"></picture> zeroshare</h3>

<p align="center">
  <strong>Share files privately. Host it yourself.</strong><br>
  End-to-end encrypted file sharing on top of any S3-compatible bucket.
</p>

---

zeroshare encrypts your files in the browser or terminal before they leave your device. The key lives in the link, never on the server, so not even the person running zeroshare can see what you send.

- 🔒 **End-to-end encrypted.** Files and their names are encrypted on your device.
- 🪣 **Your storage.** Bring any S3-compatible bucket. Uploads go straight to it.
- 📥 **Dropboxes.** Share a link and let anyone send files only you can open.
- ⏳ **Links that clean up after themselves.** Set an expiry, a download limit, or a passphrase.
- 💻 **Browser and terminal.** The same links work on the web and with the `zs` command.
- 🎨 **Yours to brand.** Your name, your logo, your colors, and sign-in with Google, GitHub, Microsoft, GitLab or any OpenID Connect provider.
- 🌍 **Speaks your language.** English, French, German, Spanish and Italian.

```console
$ zs send report.pdf
https://share.example.com/s/SThwqg#YhVu…

$ zs get 'https://share.example.com/s/SThwqg#YhVu…'
./report.pdf
```

## Get started

Read the [quickstart](https://docs.zeroshare.app/quickstart) to run your own server, then [configure](https://docs.zeroshare.app/configuration) it and install the [command-line client](https://docs.zeroshare.app/cli). Curious how it works? See [how encryption works](https://docs.zeroshare.app/encryption).

Everything else is in the [documentation](https://docs.zeroshare.app).

## License

zeroshare is open source under the [MIT license](LICENSE.md).
