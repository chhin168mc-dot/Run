# GitHub Actions របស់ Nokor

ឯកសារនេះពន្យល់ Workflow ដែលនៅសល់។ មើលលទ្ធផល Build នៅផ្ទាំង **Actions** របស់ GitHub។

## Workflow សំខាន់ៗ

| ឈ្មោះ | តួនាទី | ពេលដំណើរការ |
|---|---|---|
| `android.yml` | Build APK សម្រាប់ Android ABI ទាំង 4 និងរក្សាទុកជា Artifact។ ពេលបង្កើត tag `v*` វាអាចបង្កើត GitHub Release។ | Push ទៅ branch ដែលបានកំណត់, Pull Request, ឬ Run workflow ដោយដៃ |
| `ci.yml` | ពិនិត្យ Rust tests, Python tests, formatting និង lint។ | Pull Request, push ទៅ branch ដែលបានកំណត់, ឬ Run ដោយដៃ |
| `native-mods.yml` | Build native mods ដែលមាននៅក្នុង `native-mods/`។ | បញ្ជូន Issue តាមទម្រង់ស្នើសុំ ឬ Run ដោយដៃ |
| `mod-registry.yml` | ពិនិត្យ និង Build ផ្នែក Mod Registry នៅពេលកែប្រែឯកសារដែលពាក់ព័ន្ធ។ | Push/Pull Request ដែលប៉ះពាល់ថត Mod Registry |

## របៀប Build APK ដោយដៃ

1. បើក Repository ហើយចូល **Actions**។
2. ជ្រើស **android** នៅខាងឆ្វេង។
3. ចុច **Run workflow**។
4. ជ្រើស branch `main` ហើយចុច **Run workflow**។
5. រង់ចាំ Job `apk` ទាំង 4 ABI បញ្ចប់។
6. បើក Run ដែលបានបញ្ចប់ ហើយទាញយក Artifact `nokor-apk-arm64-v8a`, `nokor-apk-armeabi-v7a`, `nokor-apk-x86`, ឬ `nokor-apk-x86_64`។

## ចំណាំ

- កុំលុប `android.yml`, `ci.yml`, `native-mods.yml` ឬ `mod-registry.yml` ដោយមិនពិនិត្យការប្រើប្រាស់ជាមុន។
- Build APK ជោគជ័យ មិនមានន័យថា CI tests ទាំងអស់ជោគជ័យទេ។ ត្រូវពិនិត្យលទ្ធផល Job នីមួយៗ។
- APK មិនភ្ជាប់ Minecraft game files ទេ។ អ្នកប្រើត្រូវរៀបចំឯកសារហ្គេមពីច្បាប់ចម្លងដែលខ្លួនមាន។
- កុំដាក់ keystore password ឬ API token ក្នុង source code។ ប្រើ GitHub **Settings → Secrets and variables → Actions** សម្រាប់ secrets។
