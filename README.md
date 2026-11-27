# SigmaOS-wayland-portal

**Sandboxed desktop portal for SigmaOS applications.**

Applications running inside SigmaOS jails or capability sandboxes communicate
with the portal broker instead of accessing system resources directly.

## Supported Interfaces

| Request | Description |
|---------|-------------|
| `FileChooser` | Show a file picker dialog |
| `Notification` | Post a system notification |
| `ScreenCapture` | Request a screen capture session |
| `ClipboardRead` | Read clipboard content |

## See Also

- [SigmaOS-jails](https://github.com/AaryanSinghChauhan09/SigmaOS-jails)
- [SigmaOS-pledge-caps](https://github.com/AaryanSinghChauhan09/SigmaOS-pledge-caps)
- [SigmaOS-pf-firewall](https://github.com/AaryanSinghChauhan09/SigmaOS-pf-firewall)
