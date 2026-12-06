package com.hackop;

import com.hackop.gui.OpScreen;
import net.fabricmc.api.ClientModInitializer;
import net.fabricmc.fabric.api.client.event.lifecycle.v1.ClientTickEvents;
import net.fabricmc.fabric.api.client.keybinding.v1.KeyBindingHelper;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.option.KeyBinding;
import net.minecraft.client.util.InputUtil;
import net.minecraft.entity.Entity;
import net.minecraft.entity.LivingEntity;
import net.minecraft.entity.effect.StatusEffectInstance;
import net.minecraft.entity.effect.StatusEffects;
import net.minecraft.text.Text;
import org.lwjgl.glfw.GLFW;

public class HackOPClient implements ClientModInitializer {

    public static KeyBinding openOpGui, toggleAura, toggleSpeed, toggleNoFall, toggleFly;
    public static boolean auraEnabled, speedEnabled, noFallEnabled;

    @Override
    public void onInitializeClient() {
        openOpGui  = reg("open_op",      GLFW.GLFW_KEY_O);
        toggleAura = reg("toggle_aura",  GLFW.GLFW_KEY_R);
        toggleSpeed= reg("toggle_speed", GLFW.GLFW_KEY_V);
        toggleNoFall=reg("toggle_nofall",GLFW.GLFW_KEY_M);
        toggleFly  = reg("toggle_fly",   GLFW.GLFW_KEY_G);

        ClientTickEvents.END_CLIENT_TICK.register(this::onTick);
    }

    private KeyBinding reg(String n, int k) {
        return KeyBindingHelper.registerKeyBinding(
            new KeyBinding("key.hackop." + n, InputUtil.Type.KEYSYM, k, "category.hackop"));
    }

    private void onTick(MinecraftClient mc) {
        if (mc.player == null) return;

        if (openOpGui.wasPressed())   mc.setScreen(new OpScreen());
        if (toggleAura.wasPressed())  { auraEnabled = !auraEnabled; tip(mc, "Aura:" + auraEnabled); }
        if (toggleSpeed.wasPressed()) { speedEnabled = !speedEnabled; tip(mc, "Speed:" + speedEnabled); }
        if (toggleNoFall.wasPressed()){ noFallEnabled = !noFallEnabled; tip(mc, "NoFall:" + noFallEnabled); }
        if (toggleFly.wasPressed())   { mc.player.getAbilities().allowFlying = !mc.player.getAbilities().allowFlying; tip(mc, "Fly:" + mc.player.getAbilities().allowFlying); }

        if (noFallEnabled) mc.player.fallDistance = 0f;
        if (speedEnabled && mc.player.isOnGround()) {
            double yaw = Math.toRadians(mc.player.getYaw());
            mc.player.setVelocity(
                mc.player.getVelocity().x + (-Math.sin(yaw) * 0.035),
                mc.player.getVelocity().y,
                mc.player.getVelocity().z + ( Math.cos(yaw) * 0.035));
        }
        if (auraEnabled) {
            for (Entity e : mc.world.getEntities()) {
                if (e == mc.player || !(e instanceof LivingEntity)) continue;
                if (mc.player.distanceTo(e) <= 4.0f) {
                    mc.interactionManager.attackEntity(mc.player, e);
                    mc.player.swingHand(mc.player.getActiveHand());
                }
            }
        }
    }

    private void tip(MinecraftClient mc, String s) {
        if (mc.player != null) mc.player.sendMessage(Text.literal("§a[HackOP] §f" + s), true);
    }
}