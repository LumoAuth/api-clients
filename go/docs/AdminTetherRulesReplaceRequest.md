# AdminTetherRulesReplaceRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Version** | Pointer to **int32** | The version the change was made from. When the stored version is another one, nothing is changed and the answer is 409. Without it there is no such check. | [optional] 
**Fail** | Pointer to **string** | What a device does when it cannot read its rules. Not sent: no change. | [optional] 
**Message** | Pointer to **string** | What the coding agent is told when a rule blocks it. Not sent: no change. | [optional] 
**Mode** | Pointer to **string** | monitor: every rule records what it would have done and blocks nothing. enforce: Deny and Ask rules apply, except the rules that are in monitor mode themselves. A new organization starts with monitor. Not sent: no change. | [optional] 
**MonitorUntil** | Pointer to **NullableString** | With mode monitor: the day (UTC) from which the rules enforce by themselves. null: until mode is set to enforce. Not sent: no change, and null when mode is sent as enforce. | [optional] 
**AskSeconds** | Pointer to **int32** | How long an Ask rule waits for a person before the action is blocked. Not sent: no change. | [optional] 
**List** | [**[]AdminTetherRulesReplaceRequestListItem**](AdminTetherRulesReplaceRequestListItem.md) |  | 

## Methods

### NewAdminTetherRulesReplaceRequest

`func NewAdminTetherRulesReplaceRequest(list []AdminTetherRulesReplaceRequestListItem, ) *AdminTetherRulesReplaceRequest`

NewAdminTetherRulesReplaceRequest instantiates a new AdminTetherRulesReplaceRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherRulesReplaceRequestWithDefaults

`func NewAdminTetherRulesReplaceRequestWithDefaults() *AdminTetherRulesReplaceRequest`

NewAdminTetherRulesReplaceRequestWithDefaults instantiates a new AdminTetherRulesReplaceRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetVersion

`func (o *AdminTetherRulesReplaceRequest) GetVersion() int32`

GetVersion returns the Version field if non-nil, zero value otherwise.

### GetVersionOk

`func (o *AdminTetherRulesReplaceRequest) GetVersionOk() (*int32, bool)`

GetVersionOk returns a tuple with the Version field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetVersion

`func (o *AdminTetherRulesReplaceRequest) SetVersion(v int32)`

SetVersion sets Version field to given value.

### HasVersion

`func (o *AdminTetherRulesReplaceRequest) HasVersion() bool`

HasVersion returns a boolean if a field has been set.

### GetFail

`func (o *AdminTetherRulesReplaceRequest) GetFail() string`

GetFail returns the Fail field if non-nil, zero value otherwise.

### GetFailOk

`func (o *AdminTetherRulesReplaceRequest) GetFailOk() (*string, bool)`

GetFailOk returns a tuple with the Fail field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFail

`func (o *AdminTetherRulesReplaceRequest) SetFail(v string)`

SetFail sets Fail field to given value.

### HasFail

`func (o *AdminTetherRulesReplaceRequest) HasFail() bool`

HasFail returns a boolean if a field has been set.

### GetMessage

`func (o *AdminTetherRulesReplaceRequest) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *AdminTetherRulesReplaceRequest) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *AdminTetherRulesReplaceRequest) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *AdminTetherRulesReplaceRequest) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### GetMode

`func (o *AdminTetherRulesReplaceRequest) GetMode() string`

GetMode returns the Mode field if non-nil, zero value otherwise.

### GetModeOk

`func (o *AdminTetherRulesReplaceRequest) GetModeOk() (*string, bool)`

GetModeOk returns a tuple with the Mode field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMode

`func (o *AdminTetherRulesReplaceRequest) SetMode(v string)`

SetMode sets Mode field to given value.

### HasMode

`func (o *AdminTetherRulesReplaceRequest) HasMode() bool`

HasMode returns a boolean if a field has been set.

### GetMonitorUntil

`func (o *AdminTetherRulesReplaceRequest) GetMonitorUntil() string`

GetMonitorUntil returns the MonitorUntil field if non-nil, zero value otherwise.

### GetMonitorUntilOk

`func (o *AdminTetherRulesReplaceRequest) GetMonitorUntilOk() (*string, bool)`

GetMonitorUntilOk returns a tuple with the MonitorUntil field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMonitorUntil

`func (o *AdminTetherRulesReplaceRequest) SetMonitorUntil(v string)`

SetMonitorUntil sets MonitorUntil field to given value.

### HasMonitorUntil

`func (o *AdminTetherRulesReplaceRequest) HasMonitorUntil() bool`

HasMonitorUntil returns a boolean if a field has been set.

### SetMonitorUntilNil

`func (o *AdminTetherRulesReplaceRequest) SetMonitorUntilNil(b bool)`

 SetMonitorUntilNil sets the value for MonitorUntil to be an explicit nil

### UnsetMonitorUntil
`func (o *AdminTetherRulesReplaceRequest) UnsetMonitorUntil()`

UnsetMonitorUntil ensures that no value is present for MonitorUntil, not even an explicit nil
### GetAskSeconds

`func (o *AdminTetherRulesReplaceRequest) GetAskSeconds() int32`

GetAskSeconds returns the AskSeconds field if non-nil, zero value otherwise.

### GetAskSecondsOk

`func (o *AdminTetherRulesReplaceRequest) GetAskSecondsOk() (*int32, bool)`

GetAskSecondsOk returns a tuple with the AskSeconds field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAskSeconds

`func (o *AdminTetherRulesReplaceRequest) SetAskSeconds(v int32)`

SetAskSeconds sets AskSeconds field to given value.

### HasAskSeconds

`func (o *AdminTetherRulesReplaceRequest) HasAskSeconds() bool`

HasAskSeconds returns a boolean if a field has been set.

### GetList

`func (o *AdminTetherRulesReplaceRequest) GetList() []AdminTetherRulesReplaceRequestListItem`

GetList returns the List field if non-nil, zero value otherwise.

### GetListOk

`func (o *AdminTetherRulesReplaceRequest) GetListOk() (*[]AdminTetherRulesReplaceRequestListItem, bool)`

GetListOk returns a tuple with the List field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetList

`func (o *AdminTetherRulesReplaceRequest) SetList(v []AdminTetherRulesReplaceRequestListItem)`

SetList sets List field to given value.



[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


