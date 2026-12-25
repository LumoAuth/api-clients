# # AdminTetherSettingsGetResponseData

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**requireDeviceApproval** | **bool** |  | [optional]
**retentionDays** | **int** | The organization&#39;s own period. null: as long as the plan keeps records. | [optional]
**effectiveRetentionDays** | **int** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. | [optional]
**mode** | **string** | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. | [optional]
**modeReason** | **string** | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. | [optional]
**deviceSeats** | **int** | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. | [optional]
**devices** | **int** | Devices that hold a place now: active devices, and waiting ones while approval is required. | [optional]
**deviceAllowance** | **int** | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. | [optional]
**freeDevices** | **int** | Devices that every plan records at no charge. | [optional]

[[Back to Model list]](../../README.md#models) [[Back to API list]](../../README.md#endpoints) [[Back to README]](../../README.md)
