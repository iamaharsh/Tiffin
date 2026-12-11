# Google Play: what to submit for Tiffin on Android

Drafted 2026-12-09 for the owner, who creates the Play developer account and submits. Google changes its forms; check
each answer against the live form when filling it in. Lines marked **CHECK** are judgment calls where Google's current
definitions decide; when unsure, declare more rather than less (under-declaring is what gets apps removed).

## 0. Decide before the first upload: the package name

Decided 2026-12-09: the Play package name is `fyi.tiffin` (`applicationId` in
`desktop/src-tauri/gen/android/app/build.gradle.kts`; `namespace` stays `fyi.tiffin.desktop`, so the Kotlin code and the
native lookups stay put). Google Play never allows changing it after the first upload. It is a separate app from the
debug build already on the phone.

## 1. Before you press submit (blocking)

- [x] **Health Connect privacy screen.** Done 2026-12-09: Health Connect's rationale action (Android 13 and older) and
      the `VIEW_PERMISSION_USAGE` alias (14 and newer) open `PrivacyActivity`, which opens `https://tiffin.fyi/privacy/`
      and closes without starting the app. Checked in a release build on the emulator.
- [ ] **Privacy page live.** The Android section of `desktop/src/web/privacy.html` reaches `https://tiffin.fyi/privacy/`
      only with the next web release (owner's go-ahead). The policy link must work when Google reviews.
- [x] **Release build tested on the emulator** (2026-12-10). Shrinking broke label photos: ML Kit's text recognizer
      was stripped and every read failed with "Java exception was raised". Fixed with a keep rule for ML Kit in
      `gen/android/app/proguard-rules.pro`. Checked in the fixed release build: a label photo fills the form (Calories
      230, macros, 2/3 cup 55 g) and the Diary's steps line reads Health Connect. Test release builds on the emulator,
      not the phone. Retest both after any change to shrinking or ML Kit.
- [ ] **Closed testing.** Google has required new personal accounts to run a closed test with a group of testers for a
      period before a production release; check the current rule when signing up.

## 2. Your upload key (once)

1. Create it with Android Studio's `keytool` (choose one password and use it for both prompts):
   ```
   "C:\Program Files\Android\Android Studio\jbr\bin\keytool.exe" -genkey -v -keystore %USERPROFILE%\.android-keys\tiffin-upload.jks -keyalg RSA -keysize 2048 -validity 10000 -alias upload
   ```
2. Create `desktop/src-tauri/gen/android/keystore.properties` (git ignores it; never commit it):
   ```
   storeFile=C:\\Users\\<you>\\.android-keys\\tiffin-upload.jks
   keyAlias=upload
   password=<the password>
   ```
3. Back up the `.jks` file and its password somewhere safe, outside the repo and outside any synced folder. With Play
   App Signing (the default) Google keeps the key that signs the app for users; a lost upload key can be reset through
   Play support.

   The key actually made (2026-12-10): `C:\Users\Harsh\Documents\Tiffin Signing Key\tiffin-release.jks`, alias
   `tiffin` (the release workflow writes that alias). The steps above show the generic names.

4. For the release workflow's `android` job, add two repository secrets: `ANDROID_KEYSTORE_BASE64` (the `.jks` as
   base64) and `ANDROID_KEYSTORE_PASSWORD`. Without both, the job skips the bundle. From Git Bash, with `gh` logged in:
   ```
   base64 -w0 "/c/Users/Harsh/Documents/Tiffin Signing Key/tiffin-release.jks" | gh secret set ANDROID_KEYSTORE_BASE64 --repo iamaharsh/Tiffin
   grep '^password=' desktop/src-tauri/gen/android/keystore.properties | cut -d= -f2- | tr -d '\r\n' | gh secret set ANDROID_KEYSTORE_PASSWORD --repo iamaharsh/Tiffin
   ```

Without `keystore.properties` a release build is unsigned and debug builds are unaffected (`build.gradle.kts`).

## 3. Build the bundle

- Every upload needs a higher version code. It comes from the app `version` (bumped in the three manifests as for every
  release): Tauri turns 0.5.7 into version code 5007 (`gen/android/app/tauri.properties`, generated).
- In `desktop/`: `npx tauri android build --aab --target aarch64` (64-bit phones; every phone sold in recent years).
- The bundle: `desktop/src-tauri/gen/android/app/build/outputs/bundle/universalRelease/app-universal-release.aab`.

## 4. Store listing

- **App name** (30 max): `Tiffin: Recipes & Food Diary` (28).
- **Short description** (80 max): `Save recipes from any site, plan meals and groceries, and track what you eat.` (77)
- **Full description** (4,000 max):

  > Tiffin keeps your recipes and your food diary together, on your phone.
  >
  > Save recipes from the web: paste a link and Tiffin pulls in the ingredients and steps, and flags any line it isn't
  > sure about so you can fix it in one pass.
  >
  > Cook step by step with timers and scaling. Plan the week's meals, and turn them into a grocery list sorted by store
  > section. Keep track of your pantry.
  >
  > Track what you eat: log foods from the built-in database of 18,000 foods, by barcode, from a photo of the nutrition
  > label, or from your own recipes. Set a calorie target that fits your goal and follow protein, carbs and fat. Log
  > exercise and weight, and see your trends. If you allow it, Tiffin shows today's steps and active calories from
  > Health Connect.
  >
  > Private by design: no account, no ads, no tracking. Your recipes and diary stay on your phone. Barcodes and label
  > photos are read on the phone. It works offline; it goes online only when you import a recipe or look up a food on
  > Open Food Facts.
  >
  > Food data: USDA FoodData Central, Health Canada's Canadian Nutrient File and Open Food Facts.

  Don't name other apps in the listing.
- **Category:** Food & Drink.
- **Contact email:** your support address (Play shows it publicly).
- **Privacy policy:** `https://tiffin.fyi/privacy/` (the canonical address; see section 1).
- **Graphics:** app icon 512×512 PNG = `desktop/src-tauri/icons/icon.png`; a 1024×500 feature graphic (to make);
  2 to 8 phone screenshots (Home, Diary, Recipes, an open recipe, Groceries; take them on the phone).

## 5. Data safety form (App content → Data safety)

- Collects or shares any of the required user data types? **Yes** (Google's ML Kit diagnostics; Open Food Facts lookups).
- All user data encrypted in transit? **Yes** (HTTPS only; release builds forbid plain HTTP).
- A way for users to request deletion? Nothing is stored by the developer: uninstalling deletes everything and Delete
  All Health Data removes the diary. **CHECK** how the form wants that stated.

| Data type | Collected | Shared | Why, and notes |
|---|---|---|---|
| App info and performance → Diagnostics | Yes, automatic (Google's ML Kit library) | No (**CHECK**: Google processes it as the SDK provider) | Analytics. Device model and Android version, app name and version, timings, error codes; never the picture or text. Source: https://developers.google.com/ml-kit/android-data-disclosure |
| Personal info → Email address | Yes, optional | Yes, Open Food Facts (**CHECK** the user-initiated exemption) | App functionality. Sent only with an Open Food Facts lookup, as the contact Open Food Facts asks apps to give. |
| App activity → In-app search history | Yes, optional | Yes, Open Food Facts (**CHECK**) | App functionality. The search text of Search Online and looked-up barcodes. |
| Health and fitness → Fitness info | No | No | Steps and active calories are read on the phone, shown on the Diary, not stored, never sent. Data handled only on the device isn't "collected". |
| Photos and videos | No | No | Camera frames and label photos are read on the phone and never uploaded. |
| Web addresses of imported recipes | No (**CHECK**) | No | The phone downloads the page the person chose straight from that site; nothing goes to the developer. |

## 6. Health apps declaration and Health Connect (App content → Health apps)

- **Health features to declare:** nutrition and weight tracking (food diary, calorie and macro targets, weight and body
  measurements), activity logging (exercise with estimated calories), and reading Health Connect data. **CHECK** the
  names the form uses.
- **Health Connect data types** (read only; declare each with its reason):
  - **Steps (read):** "Shows the person's step total for the day on the Diary page, beside their food and exercise log,
    so they see their activity next to what they ate. Read only; not stored; not added to the calorie budget; never
    leaves the device."
  - **Active calories burned (read):** "Shows the day's active calories from Health Connect on the Diary page beside the
    exercise log, for information. Read only; not stored; not added to the calorie budget, so a workout is never counted
    twice; never leaves the device."
- The app requests only these two permissions (`AndroidManifest.xml`), and only when the person taps to show them.

## 7. Other App content answers

- Ads: **No**. In-app purchases: **No**.
- App access: everything works without an account or login.
- Target audience: **18 and over** recommended (calorie targets; under 18 gets no calculated target), which also keeps
  the app out of the Families programme. **CHECK** your choice.
- Content rating questionnaire: no violence, sexual content, gambling or user-to-user contact; expect the lowest rating.
- Government, financial, news: **No**.
- Data deletion questions: no accounts, so account deletion doesn't apply.
