# HackOP Fabric Mod

## Build
1. ដំឡើង JDK 21
2. ក្នុង folder: `./gradlew build`
3. Jar → `build/libs/hackop-1.0.0.jar`
4. ដាក់ Jar + FabricAPI → `.minecraft/mods/`

## Keys
- O → Open OP GUI
- R → KillAura | V → Speed | M → NoFall | G → Fly

## OP Bypass Vectors
Mod សាកល្បង ៦ វិធីដោយស្វ័យប្រវត្តិ៖
1. `/op <name>`
2. `/deop` → `/op` (reset cache)
3. `/execute as @s run op @s`
4. `/trigger opapi` (បើ admin ដាក់ datapack)
5. `/permission set <name> minecraft.*` (LuckPerms)
6. `/give command_block` (fallback)

## Datapack ជំនួយ (សម្រាប់ server weak)
ដាក់ `opapi` datapack ក្នុង `world/datapacks/` → trigger ដំណើរការ។