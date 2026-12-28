import django.contrib.auth.hashers
import django.core.files.storage

django.contrib.auth.hashers.SHA1PasswordHasher # reported: reference of django.contrib.auth.hashers.SHA1PasswordHasher
django.contrib.auth.hashers.UnsaltedSHA1PasswordHasher # reported: reference of django.contrib.auth.hashers.UnsaltedSHA1PasswordHasher
django.contrib.auth.hashers.UnsaltedMD5PasswordHasher # reported: reference of django.contrib.auth.hashers.UnsaltedMD5PasswordHasher
django.core.files.storage.get_storage_class(arg) # reported: call of django.core.files.storage.get_storage_class
django.contrib.auth.hashers.other(arg) # not reported: another name
note = "django.contrib.auth.hashers.SHA1PasswordHasher is removed" # not reported: a string
