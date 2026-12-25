

# AdminTetherSettingsGetResponseData


## Properties

| Name | Type | Description | Notes |
|------------ | ------------- | ------------- | -------------|
|**requireDeviceApproval** | **Boolean** |  |  [optional] |
|**retentionDays** | **Integer** | The organization&#39;s own period. null: as long as the plan keeps records. |  [optional] |
|**effectiveRetentionDays** | **Integer** | The period in force: the shorter of the own period and the plan&#39;s. null: no limit. |  [optional] |
|**mode** | [**ModeEnum**](#ModeEnum) | What devices are served now. enforce: Deny and Ask rules block or hold actions. record: rules only record what they would have done. |  [optional] |
|**modeReason** | [**ModeReasonEnum**](#ModeReasonEnum) | Why the mode is record. plan: the plan has no rules that deny. seats: fewer device seats than enrolled devices, or none. trial: an administrator keeps all rules in monitor mode. null with enforce. |  [optional] |
|**deviceSeats** | **Integer** | Lumo Tether device seats that the organization holds. Rules deny while every enrolled device has a seat. |  [optional] |
|**devices** | **Integer** | Devices that hold a place now: active devices, and waiting ones while approval is required. |  [optional] |
|**deviceAllowance** | **Integer** | How many devices the organization may have. The larger of free_devices and device_seats; exactly device_seats while the mode is enforce for the plan. null: no limit. |  [optional] |
|**freeDevices** | **Integer** | Devices that every plan records at no charge. |  [optional] |



## Enum: ModeEnum

| Name | Value |
|---- | -----|
| ENFORCE | &quot;enforce&quot; |
| RECORD | &quot;record&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



## Enum: ModeReasonEnum

| Name | Value |
|---- | -----|
| PLAN | &quot;plan&quot; |
| SEATS | &quot;seats&quot; |
| TRIAL | &quot;trial&quot; |
| UNKNOWN_DEFAULT_OPEN_API | &quot;unknown_default_open_api&quot; |



