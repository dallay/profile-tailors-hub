# Brand v3.1 visual verification

Before images were recorded against unmodified main at `03678997aa2bf78e4e2b561632dee2777a56e550`. After images are from
the built landing and the actual Hub with disposable PostgreSQL and synthetic `example.test` accounts. No production
service or private personal data was used. Hub captures and the new 320px captures are after-state only.

The first
remote [Playwright run](https://github.com/dallay/profile-tailors-hub/actions/runs/51767875025/job/160038014360)
reported the fallback avatar at 4.34:1, and the 320px hero input bottom at 522.42px against the consent banner top at
517.5px. The corrective change uses the already-approved contrast-safe muted text role on the avatar and reduces only
narrow-screen vertical spacing. Registration stays rate-limited; the brand checks share the existing tour test account
rather than adding an extra enrollment. No assertions were relaxed. The navigation contrast assertion now uses the
browser to rasterize computed CSS colors to an opaque sRGB pixel before applying WCAG luminance; the original numeric
regex treated OKLCH coordinates as RGB and produced a false failure. The 4.5:1 threshold is unchanged. The final
complete disposable PostgreSQL browser suite passed all 30 journeys without filters or retries, and seed isolation
checks passed.

The landing browser smoke verified both languages, both themes, 1440px, 390px and 320px viewports, primary and accent
tokens, no horizontal overflow and no page errors. In English at 320px, input and button bottom are 502.56px and banner
top 517.5px. In Spanish, input and button bottom are 499.13px and banner top 516px. The Hub appearance suite checks
actual mark loading and contrast in both themes, login preference inheritance and the theme transition.

## Combined-tree verification after #87

Main `9702b26d1a5d0fabfd887e44ef1a50fc17941be7` was merged normally into the branch without a conflict. The
`normalizeLinkSlug` helper and contrast-safe Links classes remain. The full marketing suite passes 197/197, including
the public design document's 33 exact color tokens per theme; Hub frontend passes 111/111. The complete product-rail
journey also passes with an actual accented, repeated-separator short name normalizing to `testing-link`, the real
duplicate submission error in both themes, and axe contrast checks of the visible link and error in each mode. Two
additional synthetic screenshots record those after-states. No provider, production data or public publishing was used.

## Screenshots

| PNG                                                                      | SHA-256                                                            |
|--------------------------------------------------------------------------|--------------------------------------------------------------------|
| [after-hub-login-dark.png](after-hub-login-dark.png)                     | `9e93cf569441126001a60c5de9f50d6c99bc1390ec46d7a322ffcbdc531e794e` |
| [after-hub-login-light.png](after-hub-login-light.png)                   | `be7e87fe4b661460efee537c07f54220dbb69b8a8ec8ebd8d87c8b09656f11a3` |
| [after-hub-workspaces-dark.png](after-hub-workspaces-dark.png)           | `7dd56c76d5ca5fdf4ed6f96316d9e070701a5758d146e4dc373aed1b22553472` |
| [after-hub-workspaces-light.png](after-hub-workspaces-light.png)         | `27363c94f983a9d73f9e4209f9160c2ec1dfb0871d8b87bf3dd1e93d0e6d54b7` |
| [after-marketing-en-dark-390.png](after-marketing-en-dark-390.png)       | `c4524d41fc12838b4112d45c1f373cd0fb17dc79a5a74588ca56aceb3ccf4f1e` |
| [after-marketing-en-light-1440.png](after-marketing-en-light-1440.png)   | `cdcf85ab2553bededca23ca7606541835b3573862de4b99759e33ab248a5298e` |
| [after-marketing-en-light-320.png](after-marketing-en-light-320.png)     | `2cd1887ba06ee756ddb6c5be73a532719b206649d8ec4da92750e6a9b63eea3e` |
| [after-marketing-es-dark-1440.png](after-marketing-es-dark-1440.png)     | `df7ea779685d255163b23b02ebf84e191e00171179e2ac4db569984c8295af0a` |
| [after-marketing-es-dark-320.png](after-marketing-es-dark-320.png)       | `7259d57e8e72fa23fa1397f5dfa91c404ec097f59a735a45e2556529feb10874` |
| [after-marketing-es-light-390.png](after-marketing-es-light-390.png)     | `cd5805cd1618cdca2612538a33e98428bcb10da50e79a23d82c3c77e4f5b34bc` |
| [before-marketing-en-dark-390.png](before-marketing-en-dark-390.png)     | `1e74f37e8e900d59a24dbbbb19172deea7096468ece0d52d23d88c13083d7378` |
| [before-marketing-en-light-1440.png](before-marketing-en-light-1440.png) | `b4c5a0ee1ee426a4c8f4187945c96aaee3c6cadff01388cabe47c0d5d19c14a7` |
| [before-marketing-es-dark-1440.png](before-marketing-es-dark-1440.png)   | `de6472354efbdc43babe37a7db9e7d55ac876f882c3d73ad9ccc0a7b654d573d` |
| [before-marketing-es-light-390.png](before-marketing-es-light-390.png)   | `28afd2d28977d77ff8ca20dedb05844657141c523446c93c1bde40062e05e0c3` |
| [brand-links-error-dark.png](brand-links-error-dark.png)                 | `a60f47e40e5e3d935dc80f2355eaf182b01654b168e6bf03538f298f3496cff8` |
| [brand-links-error-light.png](brand-links-error-light.png)               | `7a5cb1110274064efc7535d0367f847c10b07881e0cf3dcdf12d715091ff2c31` |
