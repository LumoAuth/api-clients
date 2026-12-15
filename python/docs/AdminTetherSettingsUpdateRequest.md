# AdminTetherSettingsUpdateRequest


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**require_device_approval** | **bool** |  | [optional] 
**retention_days** | **int** |  | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_settings_update_request import AdminTetherSettingsUpdateRequest

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherSettingsUpdateRequest from a JSON string
admin_tether_settings_update_request_instance = AdminTetherSettingsUpdateRequest.from_json(json)
# print the JSON string representation of the object
print(AdminTetherSettingsUpdateRequest.to_json())

# convert the object into a dict
admin_tether_settings_update_request_dict = admin_tether_settings_update_request_instance.to_dict()
# create an instance of AdminTetherSettingsUpdateRequest from a dict
admin_tether_settings_update_request_from_dict = AdminTetherSettingsUpdateRequest.from_dict(admin_tether_settings_update_request_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


