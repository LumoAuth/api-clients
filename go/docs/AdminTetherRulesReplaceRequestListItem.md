# AdminTetherRulesReplaceRequestListItem

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | Pointer to **string** |  | [optional] 
**Name** | **string** |  | 
**Effect** | **string** | ask: the action waits until a person answers; without an answer in time it is blocked. | 
**Enabled** | Pointer to **bool** |  | [optional] [default to true]
**Severity** | Pointer to **string** | How serious a match is, for alerts. | [optional] [default to "medium"]
**Mode** | Pointer to **string** | Deny and Ask rules only. monitor: this rule records what it would have done. | [optional] [default to "enforce"]
**MonitorUntil** | Pointer to **NullableString** | Deny and Ask rules with mode monitor: the day (UTC) from which the rule enforces by itself. | [optional] 
**Approver** | Pointer to **map[string]interface{}** | Ask rules only: who answers. &#x60;{\&quot;type\&quot;:\&quot;admins\&quot;}&#x60; (default), &#x60;{\&quot;type\&quot;:\&quot;user\&quot;,\&quot;user_id\&quot;:\&quot;&lt;id of a user of this organization&gt;\&quot;}&#x60; or &#x60;{\&quot;type\&quot;:\&quot;self\&quot;}&#x60; (the developer confirms in the coding tool). | [optional] 
**Match** | **map[string][]string** | tools, capabilities, risks, commands, paths, mcp_servers, repos: lists of text. Every list that is sent must match. | 
**Message** | Pointer to **NullableString** |  | [optional] 

## Methods

### NewAdminTetherRulesReplaceRequestListItem

`func NewAdminTetherRulesReplaceRequestListItem(name string, effect string, match map[string][]string, ) *AdminTetherRulesReplaceRequestListItem`

NewAdminTetherRulesReplaceRequestListItem instantiates a new AdminTetherRulesReplaceRequestListItem object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminTetherRulesReplaceRequestListItemWithDefaults

`func NewAdminTetherRulesReplaceRequestListItemWithDefaults() *AdminTetherRulesReplaceRequestListItem`

NewAdminTetherRulesReplaceRequestListItemWithDefaults instantiates a new AdminTetherRulesReplaceRequestListItem object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *AdminTetherRulesReplaceRequestListItem) GetId() string`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetIdOk() (*string, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *AdminTetherRulesReplaceRequestListItem) SetId(v string)`

SetId sets Id field to given value.

### HasId

`func (o *AdminTetherRulesReplaceRequestListItem) HasId() bool`

HasId returns a boolean if a field has been set.

### GetName

`func (o *AdminTetherRulesReplaceRequestListItem) GetName() string`

GetName returns the Name field if non-nil, zero value otherwise.

### GetNameOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetNameOk() (*string, bool)`

GetNameOk returns a tuple with the Name field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetName

`func (o *AdminTetherRulesReplaceRequestListItem) SetName(v string)`

SetName sets Name field to given value.


### GetEffect

`func (o *AdminTetherRulesReplaceRequestListItem) GetEffect() string`

GetEffect returns the Effect field if non-nil, zero value otherwise.

### GetEffectOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetEffectOk() (*string, bool)`

GetEffectOk returns a tuple with the Effect field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEffect

`func (o *AdminTetherRulesReplaceRequestListItem) SetEffect(v string)`

SetEffect sets Effect field to given value.


### GetEnabled

`func (o *AdminTetherRulesReplaceRequestListItem) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *AdminTetherRulesReplaceRequestListItem) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *AdminTetherRulesReplaceRequestListItem) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.

### GetSeverity

`func (o *AdminTetherRulesReplaceRequestListItem) GetSeverity() string`

GetSeverity returns the Severity field if non-nil, zero value otherwise.

### GetSeverityOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetSeverityOk() (*string, bool)`

GetSeverityOk returns a tuple with the Severity field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSeverity

`func (o *AdminTetherRulesReplaceRequestListItem) SetSeverity(v string)`

SetSeverity sets Severity field to given value.

### HasSeverity

`func (o *AdminTetherRulesReplaceRequestListItem) HasSeverity() bool`

HasSeverity returns a boolean if a field has been set.

### GetMode

`func (o *AdminTetherRulesReplaceRequestListItem) GetMode() string`

GetMode returns the Mode field if non-nil, zero value otherwise.

### GetModeOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetModeOk() (*string, bool)`

GetModeOk returns a tuple with the Mode field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMode

`func (o *AdminTetherRulesReplaceRequestListItem) SetMode(v string)`

SetMode sets Mode field to given value.

### HasMode

`func (o *AdminTetherRulesReplaceRequestListItem) HasMode() bool`

HasMode returns a boolean if a field has been set.

### GetMonitorUntil

`func (o *AdminTetherRulesReplaceRequestListItem) GetMonitorUntil() string`

GetMonitorUntil returns the MonitorUntil field if non-nil, zero value otherwise.

### GetMonitorUntilOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetMonitorUntilOk() (*string, bool)`

GetMonitorUntilOk returns a tuple with the MonitorUntil field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMonitorUntil

`func (o *AdminTetherRulesReplaceRequestListItem) SetMonitorUntil(v string)`

SetMonitorUntil sets MonitorUntil field to given value.

### HasMonitorUntil

`func (o *AdminTetherRulesReplaceRequestListItem) HasMonitorUntil() bool`

HasMonitorUntil returns a boolean if a field has been set.

### SetMonitorUntilNil

`func (o *AdminTetherRulesReplaceRequestListItem) SetMonitorUntilNil(b bool)`

 SetMonitorUntilNil sets the value for MonitorUntil to be an explicit nil

### UnsetMonitorUntil
`func (o *AdminTetherRulesReplaceRequestListItem) UnsetMonitorUntil()`

UnsetMonitorUntil ensures that no value is present for MonitorUntil, not even an explicit nil
### GetApprover

`func (o *AdminTetherRulesReplaceRequestListItem) GetApprover() map[string]interface{}`

GetApprover returns the Approver field if non-nil, zero value otherwise.

### GetApproverOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetApproverOk() (*map[string]interface{}, bool)`

GetApproverOk returns a tuple with the Approver field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetApprover

`func (o *AdminTetherRulesReplaceRequestListItem) SetApprover(v map[string]interface{})`

SetApprover sets Approver field to given value.

### HasApprover

`func (o *AdminTetherRulesReplaceRequestListItem) HasApprover() bool`

HasApprover returns a boolean if a field has been set.

### GetMatch

`func (o *AdminTetherRulesReplaceRequestListItem) GetMatch() map[string][]string`

GetMatch returns the Match field if non-nil, zero value otherwise.

### GetMatchOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetMatchOk() (*map[string][]string, bool)`

GetMatchOk returns a tuple with the Match field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMatch

`func (o *AdminTetherRulesReplaceRequestListItem) SetMatch(v map[string][]string)`

SetMatch sets Match field to given value.


### GetMessage

`func (o *AdminTetherRulesReplaceRequestListItem) GetMessage() string`

GetMessage returns the Message field if non-nil, zero value otherwise.

### GetMessageOk

`func (o *AdminTetherRulesReplaceRequestListItem) GetMessageOk() (*string, bool)`

GetMessageOk returns a tuple with the Message field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMessage

`func (o *AdminTetherRulesReplaceRequestListItem) SetMessage(v string)`

SetMessage sets Message field to given value.

### HasMessage

`func (o *AdminTetherRulesReplaceRequestListItem) HasMessage() bool`

HasMessage returns a boolean if a field has been set.

### SetMessageNil

`func (o *AdminTetherRulesReplaceRequestListItem) SetMessageNil(b bool)`

 SetMessageNil sets the value for Message to be an explicit nil

### UnsetMessage
`func (o *AdminTetherRulesReplaceRequestListItem) UnsetMessage()`

UnsetMessage ensures that no value is present for Message, not even an explicit nil

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


