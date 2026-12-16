# AdminTetherSettingsGetResponse


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**data** | [**AdminTetherSettingsGetResponseData**](AdminTetherSettingsGetResponseData.md) |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_settings_get_response import AdminTetherSettingsGetResponse

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherSettingsGetResponse from a JSON string
admin_tether_settings_get_response_instance = AdminTetherSettingsGetResponse.from_json(json)
# print the JSON string representation of the object
print(AdminTetherSettingsGetResponse.to_json())

# convert the object into a dict
admin_tether_settings_get_response_dict = admin_tether_settings_get_response_instance.to_dict()
# create an instance of AdminTetherSettingsGetResponse from a dict
admin_tether_settings_get_response_from_dict = AdminTetherSettingsGetResponse.from_dict(admin_tether_settings_get_response_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


