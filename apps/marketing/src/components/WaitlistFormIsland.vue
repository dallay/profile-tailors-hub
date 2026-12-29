<script lang="ts" setup>
import {useTemplateRef} from "vue";
import {useWaitlistForm} from "./useWaitlistForm";

const root = useTemplateRef<HTMLElement>("root");
useWaitlistForm(root);
</script>

<template>
  <div ref="root" class="contents">
    <slot/>
  </div>
</template>
