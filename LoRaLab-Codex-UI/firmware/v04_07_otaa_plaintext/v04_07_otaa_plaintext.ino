#include <RadioLib.h>
#include <SPI.h>
#include <nvs.h>

#include <algorithm>

#if __has_include("credentials.h")
#include "credentials.h"
#else
constexpr uint64_t kJoinEui = 0;
constexpr uint64_t kDevEui = 0;
constexpr uint8_t kAppKey[16] = {};
#endif

constexpr uint8_t kSck = 18;
constexpr uint8_t kMiso = 19;
constexpr uint8_t kMosi = 23;
constexpr uint8_t kNss = 13;
constexpr uint8_t kReset = 16;
constexpr uint8_t kDio0 = 27;
constexpr uint8_t kDio1 = 17;
constexpr uint8_t kAuroraSetupPin = 15;
constexpr uint32_t kSpiClockHz = 1000000;

constexpr uint32_t kRadioFrequencyHz = 923200000;
constexpr uint8_t kDataRate = 2;
constexpr int8_t kTxPowerDbm = 10;
constexpr uint8_t kFPort = 10;
constexpr uint8_t kUplinkCount = 3;
constexpr unsigned long kUplinkIntervalMs = 120000;
constexpr char kNvsNamespace[] = "loralab-v0407";
constexpr char kNoncesKey[] = "nonces";
constexpr char kJoinPendingKey[] = "join_pending";

Module radioModule(kNss, kDio0, kReset, kDio1, SPI,
                   SPISettings(kSpiClockHz, MSBFIRST, SPI_MODE0));
SX1276 radio(&radioModule);
LoRaWANNode node(&radio, &AS923);
nvs_handle_t nonceStorage;
uint8_t uplinkSequence = 0;

static void stopTest(const char* message, int status) {
  Serial.printf("STOP %s (status %d)\n", message, status);
  for (;;) {
    delay(1000);
  }
}

static void requireOk(int status, const char* message) {
  if (status != 0) {
    stopTest(message, status);
  }
}

static void restoreNonces(uint8_t* buffer, size_t length) {
  size_t storedLength = length;
  requireOk(nvs_get_blob(nonceStorage, kNoncesKey, buffer, &storedLength),
            "gagal membaca nonce dari NVS");
  if (storedLength != length) {
    stopTest("panjang rekaman nonce berbeda", ESP_ERR_NVS_INVALID_LENGTH);
  }
}

static void storeNonces(uint8_t* buffer, size_t length) {
  requireOk(nvs_set_blob(nonceStorage, kNoncesKey, buffer, length),
            "gagal menulis nonce ke NVS");
  requireOk(nvs_commit(nonceStorage), "gagal menyimpan nonce ke NVS");
  requireOk(nvs_set_u8(nonceStorage, kJoinPendingKey, 0), "gagal menutup catatan join");
  requireOk(nvs_commit(nonceStorage), "gagal menyimpan status join");
}

void setup() {
  Serial.begin(115200);
  delay(500);
  Serial.println("V04-07 | OTAA 1.0.4 | AS923-1 | 3 paket uji");

  const bool hasAppKey = std::any_of(kAppKey, kAppKey + sizeof(kAppKey),
                                    [](uint8_t byte) { return byte != 0; });
  if (kDevEui == 0 || !hasAppKey) {
    stopTest("siapkan DevEUI dan AppKey uji di credentials.h", ESP_ERR_INVALID_ARG);
  }

  requireOk(nvs_open(kNvsNamespace, NVS_READWRITE, &nonceStorage), "gagal membuka NVS uji");
  uint8_t joinPending = 0;
  const esp_err_t pendingStatus = nvs_get_u8(nonceStorage, kJoinPendingKey, &joinPending);
  if (pendingStatus != ESP_ERR_NVS_NOT_FOUND) {
    requireOk(pendingStatus, "gagal membaca status join");
  }
  if (joinPending != 0) {
    stopTest("join sebelumnya terputus dan penyimpanan nonce belum terkonfirmasi",
             ESP_ERR_INVALID_STATE);
  }

  SPI.begin(kSck, kMiso, kMosi, kNss);
  pinMode(kAuroraSetupPin, OUTPUT);
  digitalWrite(kAuroraSetupPin, LOW);
  delay(100);
  Serial.println("Aurora V3 | SPI 1 MHz | GPIO15 LOW");
  ConfigLoRa_t radioConfig;
  radioConfig.frequency = kRadioFrequencyHz;
  radioConfig.power = kTxPowerDbm;
  requireOk(radio.begin(radioConfig), "inisialisasi SX1276 gagal");
  requireOk(node.beginOTAA(kJoinEui, kDevEui, nullptr, kAppKey), "konfigurasi OTAA gagal");

  size_t storedLength = 0;
  const esp_err_t nonceStatus = nvs_get_blob(nonceStorage, kNoncesKey, nullptr, &storedLength);
  if (nonceStatus != ESP_ERR_NVS_NOT_FOUND) {
    requireOk(nonceStatus, "gagal menemukan rekaman nonce");
    node.setCallbackRestorePersistence(restoreNonces);
    requireOk(node.loadBuffers(), "nonce tersimpan tidak cocok dengan profil uji");
  }
  node.setCallbackStorePersistence(storeNonces);
  node.setADR(false);
  requireOk(node.setDatarate(kDataRate), "DR2 tidak tersedia");
  requireOk(node.setTxPower(kTxPowerDbm), "daya radio uji tidak tersedia");
  node.setDutyCycle(true);

  // Pertahankan tanda ini sampai RadioLib menyimpan nonce setelah JoinRequest.
  requireOk(nvs_set_u8(nonceStorage, kJoinPendingKey, 1), "gagal mencatat percobaan join");
  requireOk(nvs_commit(nonceStorage), "gagal menyimpan awal percobaan join");
  Serial.println("EV_JOINING");
  const int16_t joinStatus = node.activateOTAA();
  if (joinStatus != RADIOLIB_LORAWAN_NEW_SESSION) {
    stopTest("OTAA belum berhasil", joinStatus);
  }
  Serial.println("EV_JOINED");
}

void loop() {
  if (uplinkSequence == kUplinkCount) {
    delay(1000);
    return;
  }

  const auto waitMs = node.timeUntilUplink();
  if (waitMs > 0) {
    delay(waitMs + 1);
  }

  ++uplinkSequence;
  const uint8_t payload[] = {0, 0, 0, uplinkSequence};
  const int16_t status = node.sendReceive(payload, sizeof(payload), kFPort, false);
  if (status < RADIOLIB_ERR_NONE) {
    stopTest("uplink uji gagal", status);
  }
  Serial.printf("TX_COMPLETE paket=%u FCntUp=%lu FPort=%u RX=%d\n",
                static_cast<unsigned>(uplinkSequence),
                static_cast<unsigned long>(node.getFCntUp()),
                static_cast<unsigned>(kFPort), status);

  if (uplinkSequence == kUplinkCount) {
    Serial.println("UJI_SELESAI periksa tiga uplink di LoRaLab");
  } else {
    delay(kUplinkIntervalMs);
  }
}
