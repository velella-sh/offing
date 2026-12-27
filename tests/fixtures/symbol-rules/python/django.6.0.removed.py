import django.forms.renderers
import django.db.models.enums
import django.utils.itercompat

django.forms.renderers.DjangoDivFormRenderer # reported: reference of django.forms.renderers.DjangoDivFormRenderer
django.forms.renderers.Jinja2DivFormRenderer # reported: reference of django.forms.renderers.Jinja2DivFormRenderer
django.db.models.enums.ChoicesMeta # reported: reference of django.db.models.enums.ChoicesMeta
django.utils.itercompat.is_iterable(arg) # reported: call of django.utils.itercompat.is_iterable
django.forms.renderers.other(arg) # not reported: another name
note = "django.forms.renderers.DjangoDivFormRenderer is removed" # not reported: a string
