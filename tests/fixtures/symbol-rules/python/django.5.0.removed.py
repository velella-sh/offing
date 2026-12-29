import django.utils
import django.utils.timezone
import django.contrib.sessions.serializers
import django.contrib.gis.admin
import django.contrib.auth.hashers

django.utils.baseconv # reported: reference of django.utils.baseconv
django.utils.datetime_safe # reported: reference of django.utils.datetime_safe
django.utils.timezone.utc # reported: reference of django.utils.timezone.utc
django.contrib.sessions.serializers.PickleSerializer # reported: reference of django.contrib.sessions.serializers.PickleSerializer
django.contrib.gis.admin.GeoModelAdmin # reported: reference of django.contrib.gis.admin.GeoModelAdmin
django.contrib.gis.admin.OSMGeoAdmin # reported: reference of django.contrib.gis.admin.OSMGeoAdmin
django.contrib.gis.admin.OpenLayersWidget # reported: reference of django.contrib.gis.admin.OpenLayersWidget
django.contrib.auth.hashers.CryptPasswordHasher # reported: reference of django.contrib.auth.hashers.CryptPasswordHasher
django.utils.other(arg) # not reported: another name
note = "django.utils.baseconv is removed" # not reported: a string
