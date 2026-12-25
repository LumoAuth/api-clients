# McpServerRuntimeConfigResponseToolPolicy

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Enabled** | Pointer to **bool** |  | [optional] 
**Rules** | Pointer to **map[string]interface{}** | The rule of each of the six kinds: read, write, execute, external, destructive, admin. | [optional] 

## Methods

### NewMcpServerRuntimeConfigResponseToolPolicy

`func NewMcpServerRuntimeConfigResponseToolPolicy() *McpServerRuntimeConfigResponseToolPolicy`

NewMcpServerRuntimeConfigResponseToolPolicy instantiates a new McpServerRuntimeConfigResponseToolPolicy object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewMcpServerRuntimeConfigResponseToolPolicyWithDefaults

`func NewMcpServerRuntimeConfigResponseToolPolicyWithDefaults() *McpServerRuntimeConfigResponseToolPolicy`

NewMcpServerRuntimeConfigResponseToolPolicyWithDefaults instantiates a new McpServerRuntimeConfigResponseToolPolicy object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetEnabled

`func (o *McpServerRuntimeConfigResponseToolPolicy) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *McpServerRuntimeConfigResponseToolPolicy) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *McpServerRuntimeConfigResponseToolPolicy) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *McpServerRuntimeConfigResponseToolPolicy) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.

### GetRules

`func (o *McpServerRuntimeConfigResponseToolPolicy) GetRules() map[string]interface{}`

GetRules returns the Rules field if non-nil, zero value otherwise.

### GetRulesOk

`func (o *McpServerRuntimeConfigResponseToolPolicy) GetRulesOk() (*map[string]interface{}, bool)`

GetRulesOk returns a tuple with the Rules field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRules

`func (o *McpServerRuntimeConfigResponseToolPolicy) SetRules(v map[string]interface{})`

SetRules sets Rules field to given value.

### HasRules

`func (o *McpServerRuntimeConfigResponseToolPolicy) HasRules() bool`

HasRules returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


