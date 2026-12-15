# AdminTetherSettingsGetResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**require_device_approval** | **bool** |  | [optional] 
**retention_days** | **int** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional] 
**effective_retention_days** | **int** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional] 

## Example

```python
from lumoauth_api_client.models.admin_tether_settings_get_response_data import AdminTetherSettingsGetResponseData

# TODO update the JSON string below
json = "{}"
# create an instance of AdminTetherSettingsGetResponseData from a JSON string
admin_tether_settings_get_response_data_instance = AdminTetherSettingsGetResponseData.from_json(json)
# print the JSON string representation of the object
print(AdminTetherSettingsGetResponseData.to_json())

# convert the object into a dict
admin_tether_settings_get_response_data_dict = admin_tether_settings_get_response_data_instance.to_dict()
# create an instance of AdminTetherSettingsGetResponseData from a dict
admin_tether_settings_get_response_data_from_dict = AdminTetherSettingsGetResponseData.from_dict(admin_tether_settings_get_response_data_dict)
```
[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


