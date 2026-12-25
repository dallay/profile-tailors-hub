<script setup lang="ts">
import { ref } from 'vue';
import { Carousel, CarouselContent, CarouselItem, CarouselNext, CarouselPrevious, type CarouselApi } from '@/components/ui/carousel';
import { Combobox, ComboboxAnchor, ComboboxInput } from '@/components/ui/combobox';
import { Command, CommandInput } from '@/components/ui/command';
import { InputGroup, InputGroupAddon, InputGroupInput } from '@/components/ui/input-group';

const selected = ref(-1);
const clicks = ref(0);
function init(api: CarouselApi) {
    selected.value = api.selectedScrollSnap();
    api.on('select', (carousel) => { selected.value = carousel.selectedScrollSnap(); });
}
</script>

<template>
    <main class="flex flex-col gap-8 p-8">
        <section style="width: 320px">
            <Carousel aria-label="Example slides" @init-api="init">
                <CarouselContent>
                    <CarouselItem>One <input id="slide-input" aria-label="Slide field" value="abcdef" /></CarouselItem>
                    <CarouselItem>Two</CarouselItem>
                    <CarouselItem>Three</CarouselItem>
                </CarouselContent>
                <CarouselPrevious />
                <CarouselNext />
            </Carousel>
            <output id="selected">{{ selected }}</output>
        </section>
        <section id="command-proof" style="width: 320px">
            <button type="button" id="before-command">Before command</button>
            <Command><CommandInput aria-label="Search commands" /></Command>
            <button type="button" id="after-command">After command</button>
        </section>
        <section id="combobox-proof" style="width: 320px">
            <button type="button" id="before-combobox">Before combobox</button>
            <Combobox><ComboboxAnchor><ComboboxInput aria-label="Search options" /></ComboboxAnchor></Combobox>
            <button type="button" id="after-combobox">After combobox</button>
        </section>
        <section id="default-addon" style="width: 320px">
            <InputGroup>
                <InputGroupAddon>Search</InputGroupAddon>
                <InputGroupInput id="addon-field" aria-label="Search field" />
                <InputGroupAddon align="inline-end"><button id="addon-action" type="button" @click="clicks++">Action</button></InputGroupAddon>
            </InputGroup>
            <output id="clicks">{{ clicks }}</output>
        </section>
    </main>
</template>
