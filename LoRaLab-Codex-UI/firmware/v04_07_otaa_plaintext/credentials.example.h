#pragma once

#include <stdint.h>

// Isi credentials.h lokal dengan identitas perangkat uji terpisah.
// Urutan angka EUI mengikuti tampilan heksadesimal di LoRaLab.
constexpr uint64_t kJoinEui = 0x0000000000000000ULL;
constexpr uint64_t kDevEui = 0x0000000000000000ULL;
constexpr uint8_t kAppKey[16] = {};
