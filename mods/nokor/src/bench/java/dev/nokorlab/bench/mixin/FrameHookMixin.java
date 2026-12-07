package dev.nokorlab.bench.mixin;

import dev.nokorlab.bench.VanillaBench;

import net.minecraft.client.Minecraft;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Minecraft.class)
public abstract class FrameHookMixin {
    @Inject(method = "runTick", at = @At("HEAD"))
    private void nokorBenchFrame(boolean advanceGameTime, CallbackInfo callback) {
        VanillaBench.frame((Minecraft) (Object) this);
    }
}
