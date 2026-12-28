<script lang="ts" setup>
import type { HTMLAttributes } from 'vue';
import type { OTPInputEmits, OTPInputProps } from 'vue-input-otp';
import { OTPInput } from 'vue-input-otp';
import { reactiveOmit } from '@vueuse/core';
import { useForwardPropsEmits } from 'reka-ui';

const props = defineProps<OTPInputProps & { class?: HTMLAttributes['class'] }>();

const emits = defineEmits<OTPInputEmits>();

const delegatedProps = reactiveOmit(props, 'class');

const forwarded = useForwardPropsEmits(delegatedProps, emits);
</script>

<template>
    <OTPInput
        v-slot="slotProps"
        :container-class="cn('gap-2 flex items-center has-disabled:opacity-50', props.class)"
        :spellcheck="false"
        class="disabled:cursor-not-allowed"
        data-slot="input-otp"
        v-bind="forwarded"
    >
        <slot v-bind="slotProps" />
    </OTPInput>
</template>
