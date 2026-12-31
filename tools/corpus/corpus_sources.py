"""Where the public sample files come from (see docs/learnings/corpus.md)."""

TEACURRAN_REPO = "https://github.com/teacurran/appleworks-parser"
DEXVERT_ROOT = "https://sembiance.com/fileFormatSamples/document"
DEXVERT_DIRS = ["clarisWorks", "clarisWorksDatabase"]
INFINITE_MAC_ZIP = "https://raw.githubusercontent.com/mihaip/infinite-mac/main/Library/Productivity/ClarisWorks.zip"

# LibreOffice core (MPL-2.0): writerperfect's libmwaw import tests, pinned to one commit. Each
# entry is the path under LIBREOFFICE_ROOT/<kind>/libmwaw/pass/ and the sha256 of the file as
# published; `.hqx` files are BinHex and land as their data fork. ClarisResolve_1.0 and
# ClarisDraw are other Claris products (no `BOBO` at bytes 4-7) and are dropped like the
# Infinite Mac libraries. libmwaw's own regression set and fuzzing seeds are left out until
# the maintainer decides on them (their licence is not stated).
LIBREOFFICE_COMMIT = "3a75f4177b52553357635839b6b6772d339b270e"
LIBREOFFICE_ROOT = f"https://raw.githubusercontent.com/LibreOffice/core/{LIBREOFFICE_COMMIT}/writerperfect/qa/unit/data"
LIBREOFFICE_FILES = [
    ("writer/ClarisWorks_1.0", "7f580793734abdfc4afb0fa9f22d74f4e9d8c8fb717ef844aeb13021b40debaa"),
    ("writer/ClarisWorks_2.0", "f430087f8b1ebddfebdcf8f2955531e182d178c512c456a9f1259dc46b9f8b63"),
    ("writer/ClarisWorks_6.0.cwk", "1b13048f8e947fcfe5113f428b469a6b43c4e391273ddc6cf567cdce6b625adc"),
    ("calc/ClarisResolve_1.0.hqx", "4ba639eddb9922840282b4970c914e5d84d72e84ca18a6ae476f611819bf0f5c"),
    ("calc/ClarisWorks_2.0.hqx", "fcb281b3145562a09dee6cdd7d579aefeee64a197742c6c2e75d303b27ce8b1a"),
    ("calc/ClarisWorks_4.0.hqx", "3279d722d44a170ddb73e20a0d86d6f08839bd748057e153fbe23b80a5238dd6"),
    ("calc/ClarisWorks_5.0.cwk", "50cc30926962cd9208db84d50abac461fac043f97a94895cd66392ac56ee8095"),
    ("calc/ClarisWorks_6.0.cwk", "4826f0e8bb81746beb65b2f153c0b6d34b1ce4a8c9571d9c8944d7ebd3f45363"),
    ("calc/ClarisWorks_DB.cwk", "2e926a1c150f922e08335cb25578798503751db83138af02ff9cce9ef028cd1a"),
    ("calc/ClarisWorks_DB_2.0.hqx", "fc634c152cf75391aea6c4582ded431d54b17a768610a981fa03dd2c7cb3033c"),
    ("calc/ClarisWorks_DB_4.0.hqx", "263c2fda2c91e3bf8661fe89beacb3a40dc07f5d865ed50251a5d4cd9a8731a4"),
    ("calc/ClarisWorks_DB_5.0.cwk", "dd5a44486da9ab420e79324bcb7c14baa1017263ed127b63298f69d77e0c6f02"),
    ("draw/ClarisDraw.hqx", "94f80d6aa13f2eb28466e12163f47c77edece57d6fe9018b60b70edb06161406"),
    ("draw/ClarisWorks_2.0.hqx", "8b95d49270233d9c62c21b58ed5a790f6493e2c5a40109b5b78b9c7d0ac9ffc1"),
    ("draw/ClarisWorks_4.0.hqx", "f9d8661a45b135f69764e887373a6e50a3ce0f25f959a2e0dd16c25ce6b907a4"),
    ("draw/ClarisWorks_5.0.cwk", "d7e648509e0f536cf892c31b113de8332986e9e276717dd58bd2a0869fc47fe7"),
    ("draw/ClarisWorks_6.0.cwk", "2124f7a4fb44b92181291bb5ed50d54261e9583f783cc38a78d5aa65fc9fefad"),
    ("impress/ClarisWorks_6.0.cwk", "98546571dff6ed30a2bda705cf71565a575ec8599edcba232b49a8970a656b81"),
]
