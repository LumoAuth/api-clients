# AdminTetherSettingsGetResponseData


## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**require_device_approval** | **bool** |  | [optional] 
**retention_days** | **int** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional] 
**effective_retention_days** | **int** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional] 
**mode** | **str** | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. | [optional] 
**mode_reason** | **str** | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. | [optional] 
**device_seats** | **int** | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. | [optional] 
**devices** | **int** | Devices that hold a place now: active devices, and waiting ones while approval is required. | [optional] 
**device_allowance** | **int** | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. | [optional] 
**free_devices** | **int** | Devices that every plan records at no charge. | [optional] 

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


