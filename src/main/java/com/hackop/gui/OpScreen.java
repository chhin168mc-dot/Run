package com.hackop.gui;

import com.hackop.OpBypass;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.DrawContext;
import net.minecraft.client.gui.screen.Screen;
import net.minecraft.client.gui.widget.ButtonWidget;
import net.minecraft.client.gui.widget.TextFieldWidget;
import net.minecraft.text.Text;

public class OpScreen extends Screen {

    private TextFieldWidget nameField;
    private final String defaultName;

    public OpScreen() {
        super(Text.literal("§6§lGive OP (Bypass)"));
        MinecraftClient mc = MinecraftClient.getInstance();
        this.defaultName = mc.player != null ? mc.player.getGameProfile().getName() : "";
    }

    @Override
    protected void init() {
        int cx = this.width / 2;
        int cy = this.height / 2;

        this.nameField = new TextFieldWidget(this.textRenderer, cx - 100, cy - 10, 200, 20, Text.literal("Player"));
        this.nameField.setMaxLength(16);
        this.nameField.setText(defaultName);
        this.nameField.setFocused(true);
        this.addDrawableChild(this.nameField);
        this.setInitialFocus(this.nameField);

        this.addDrawableChild(ButtonWidget.builder(
            Text.literal("§a§l✔ យក OP ភ្លាម (6 vectors)"),
            btn -> giveOp(this.nameField.getText().trim())
        ).dimensions(cx - 100, cy + 20, 200, 22).build());

        this.addDrawableChild(ButtonWidget.builder(
            Text.literal("§cបិទ"), btn -> this.close()
        ).dimensions(cx - 100, cy + 50, 200, 20).build());
    }

    @Override
    public boolean keyPressed(int keyCode, int scanCode, int modifiers) {
        if (keyCode == 257) { giveOp(this.nameField.getText().trim()); return true; }
        return super.keyPressed(keyCode, scanCode, modifiers);
    }

    private void giveOp(String name) {
        MinecraftClient mc = MinecraftClient.getInstance();
        if (mc.player == null) return;
        if (name.isEmpty()) {
            mc.player.sendMessage(Text.literal("§cបញ្ចូលឈ្មោះសិន!"), true);
            return;
        }
        OpBypass.run(name);
        this.close();
    }

    @Override
    public void render(DrawContext ctx, int mouseX, int mouseY, float delta) {
        this.renderBackground(ctx, mouseX, mouseY, delta);
        ctx.drawCenteredTextWithShadow(this.textRenderer, this.title, this.width / 2, this.height / 2 - 45, 0xFFFFFF);
        ctx.drawCenteredTextWithShadow(this.textRenderer,
            Text.literal("§7ដាក់ឈ្មោះ → Enter (§7bypass auto 6វិធី§7)"),
            this.width / 2, this.height / 2 - 30, 0xAAAAAA);
        super.render(ctx, mouseX, mouseY, delta);
    }

    @Override
    public boolean shouldPause() { return false; }
}