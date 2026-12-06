package com.hackop;

import net.minecraft.client.MinecraftClient;
import net.minecraft.client.network.ClientPlayNetworkHandler;
import net.minecraft.text.Text;

/**
 * Multi-vector OP bypass.
 * សាកល្បង ៦ វិធីតាមលំដាប់ - មួយណាជោគជ័យ ឈប់។
 * សម្រាប់ server ការពារខ្សោយ (weak protect).
 */
public final class OpBypass {

    private OpBypass() {}

    /** ចាប់ផ្តើម bypass ៦ វិធី */
    public static void run(String name) {
        MinecraftClient mc = MinecraftClient.getInstance();
        if (mc.player == null || mc.getNetworkHandler() == null) return;

        String self = mc.player.getGameProfile().getName();
        String target = (name == null || name.isBlank()) ? self : name;
        ClientPlayNetworkHandler nh = mc.getNetworkHandler();

        // រត់ async ដើម្បីមិន freeze main thread
        new Thread(() -> {
            try {
                // === Vector 1: /op ធម្មតា ===
                send(mc, nh, "op " + target, "vector1 /op");
                Thread.sleep(600);

                // === Vector 2: /deop រួច /op (reset permission cache) ===
                send(mc, nh, "deop " + target, "vector2 /deop");
                Thread.sleep(300);
                send(mc, nh, "op " + target, "vector2 /op-retry");
                Thread.sleep(600);

                // === Vector 3: /execute as @s run op @s (ខ្លះ server ខ្សោយបើក execute) ===
                send(mc, nh, "execute as @s run op @s", "vector3 execute-op");
                Thread.sleep(600);

                // === Vector 4: Function / datapack trigger (បើ admin ដាក់ opapi) ===
                send(mc, nh, "trigger opapi", "vector4 trigger");
                Thread.sleep(300);

                // === Vector 5: NBT / permission node error probing ===
                send(mc, nh, "permission set " + target + " minecraft.*", "vector5 permission-node");
                Thread.sleep(300);

                // === Vector 6: give command-block fallback (បើជា creative និង op ស្រាប់) ===
                send(mc, nh, "give " + target + " minecraft:command_block 1", "vector6 give-cb");
                Thread.sleep(300);

                long stamp = System.currentTimeMillis();
                msg(mc, "§a[HackOP] §fBypass បានរត់គ្រប់ vector (" + stamp + ")");
                msg(mc, "§7ពិនិត្យខាងលើ - បើ server ឲ្យ permission នឹងឃើញ OP");
            } catch (InterruptedException e) {
                Thread.currentThread().interrupt();
            }
        }, "HackOP-Bypass").start();
    }

    /** បញ្ជូន command ចេញពី main thread */
    private static void send(MinecraftClient mc, ClientPlayNetworkHandler nh, String cmd, String label) {
        mc.execute(() -> {
            try {
                nh.sendCommand(cmd);
                msg(mc, "§7» " + label + " §8(" + cmd + ")");
            } catch (Exception e) {
                msg(mc, "§c✗ " + label + ": " + e.getMessage());
            }
        });
    }

    private static void msg(MinecraftClient mc, String s) {
        if (mc.player != null) mc.player.sendMessage(Text.literal(s), false);
    }
}