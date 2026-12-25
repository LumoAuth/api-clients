# LumoAuth.ApiClient.Model.AdminTetherSettingsGetResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**RequireDeviceApproval** | **bool** |  | [optional] 
**RetentionDays** | **int?** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional] 
**EffectiveRetentionDays** | **int?** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional] 
**Mode** | **string** | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. | [optional] 
**ModeReason** | **string** | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. | [optional] 
**DeviceSeats** | **int** | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. | [optional] 
**Devices** | **int** | Devices that hold a place now: active devices, and waiting ones while approval is required. | [optional] 
**DeviceAllowance** | **int?** | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. | [optional] 
**FreeDevices** | **int** | Devices that every plan records at no charge. | [optional] 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)

