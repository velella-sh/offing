import django.utils.encoding
import django.utils.translation
import django.utils.http
import django.utils.text
import django.conf.urls

django.utils.encoding.force_text(arg) # reported: call of django.utils.encoding.force_text
django.utils.encoding.smart_text(arg) # reported: call of django.utils.encoding.smart_text
django.utils.translation.ugettext(arg) # reported: call of django.utils.translation.ugettext
django.utils.translation.ugettext_lazy(arg) # reported: call of django.utils.translation.ugettext_lazy
django.utils.translation.ugettext_noop(arg) # reported: call of django.utils.translation.ugettext_noop
django.utils.translation.ungettext(arg) # reported: call of django.utils.translation.ungettext
django.utils.translation.ungettext_lazy(arg) # reported: call of django.utils.translation.ungettext_lazy
django.utils.http.urlquote(arg) # reported: call of django.utils.http.urlquote
django.utils.http.urlquote_plus(arg) # reported: call of django.utils.http.urlquote_plus
django.utils.http.urlunquote(arg) # reported: call of django.utils.http.urlunquote
django.utils.http.urlunquote_plus(arg) # reported: call of django.utils.http.urlunquote_plus
django.utils.text.unescape_entities(arg) # reported: call of django.utils.text.unescape_entities
django.conf.urls.url(arg) # reported: call of django.conf.urls.url
django.utils.encoding.other(arg) # not reported: another name
note = "django.utils.encoding.force_text is removed" # not reported: a string
