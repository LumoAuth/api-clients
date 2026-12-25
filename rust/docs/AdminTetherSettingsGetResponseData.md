# AdminTetherSettingsGetResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**require_device_approval** | Option<**bool**> |  | [optional]
**retention_days** | Option<**i32**> | The organization's own period. null: as long as the plan keeps records. | [optional]
**effective_retention_days** | Option<**i32**> | The period in force: the shorter of the own period and the plan's. null: no limit. | [optional]
**mode** | Option<**String**> | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. | [optional]
**mode_reason** | Option<**String**> | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. | [optional]
**device_seats** | Option<**i32**> | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. | [optional]
**devices** | Option<**i32**> | Devices that hold a place now: active devices, and waiting ones while approval is required. | [optional]
**device_allowance** | Option<**i32**> | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. | [optional]
**free_devices** | Option<**i32**> | Devices that every plan records at no charge. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


