# AdminAgentLimitsCreateRequest

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Action** | **string** | The action that the rule limits, in the form &lt;resource&gt;:&lt;action&gt;, for example refunds:create. refunds:* covers every action of the resource. * covers every action and takes max_count only. The dot form (refunds.create) is refused. A tool of an MCP server is mcp:&lt;server id&gt;:&lt;tool&gt;, with the tool name as the server spells it (at most 80 bytes; no \&quot;/\&quot;, \&quot;:\&quot;, \&quot;#\&quot;, \&quot;*\&quot; or control character); mcp:&lt;server id&gt;:* covers every tool of the server. | 
**AgentId** | Pointer to **NullableString** | The agent that the rule is for. Leave it out, or send null, for a rule that applies to every agent of the organization. | [optional] 
**Scope** | Pointer to **string** | What gets its own counter: agent (default), user (the user whom the agent acts for), task (one just-in-time task) or organization (every agent together). | [optional] 
**Window** | **string** | The time over which the rule counts: minute, hour, day or month (aligned to the clock in UTC), or task (the whole life of one just-in-time task). | 
**MaxCount** | Pointer to **NullableInt32** | The most uses in one window: a whole number from 1 to 1,000,000. | [optional] 
**MaxAmount** | Pointer to **NullableString** | The most that the amounts of the uses may sum up to in one window, as a decimal string such as \&quot;500.00\&quot;. Needs currency. A call for an action with such a rule must state its amount. | [optional] 
**Currency** | Pointer to **NullableString** | The ISO 4217 code of max_amount in upper case, for example USD. Amounts in another currency are not counted by this rule; they need a rule of their own. | [optional] 
**OnExceed** | Pointer to **string** | deny (default): a use over the ceiling is refused. review: it is sent to a person, and counted when that person approves it. | [optional] 
**Enabled** | Pointer to **bool** | false switches the rule off without deleting it. Default true. | [optional] 

## Methods

### NewAdminAgentLimitsCreateRequest

`func NewAdminAgentLimitsCreateRequest(action string, window string, ) *AdminAgentLimitsCreateRequest`

NewAdminAgentLimitsCreateRequest instantiates a new AdminAgentLimitsCreateRequest object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAdminAgentLimitsCreateRequestWithDefaults

`func NewAdminAgentLimitsCreateRequestWithDefaults() *AdminAgentLimitsCreateRequest`

NewAdminAgentLimitsCreateRequestWithDefaults instantiates a new AdminAgentLimitsCreateRequest object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetAction

`func (o *AdminAgentLimitsCreateRequest) GetAction() string`

GetAction returns the Action field if non-nil, zero value otherwise.

### GetActionOk

`func (o *AdminAgentLimitsCreateRequest) GetActionOk() (*string, bool)`

GetActionOk returns a tuple with the Action field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAction

`func (o *AdminAgentLimitsCreateRequest) SetAction(v string)`

SetAction sets Action field to given value.


### GetAgentId

`func (o *AdminAgentLimitsCreateRequest) GetAgentId() string`

GetAgentId returns the AgentId field if non-nil, zero value otherwise.

### GetAgentIdOk

`func (o *AdminAgentLimitsCreateRequest) GetAgentIdOk() (*string, bool)`

GetAgentIdOk returns a tuple with the AgentId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAgentId

`func (o *AdminAgentLimitsCreateRequest) SetAgentId(v string)`

SetAgentId sets AgentId field to given value.

### HasAgentId

`func (o *AdminAgentLimitsCreateRequest) HasAgentId() bool`

HasAgentId returns a boolean if a field has been set.

### SetAgentIdNil

`func (o *AdminAgentLimitsCreateRequest) SetAgentIdNil(b bool)`

 SetAgentIdNil sets the value for AgentId to be an explicit nil

### UnsetAgentId
`func (o *AdminAgentLimitsCreateRequest) UnsetAgentId()`

UnsetAgentId ensures that no value is present for AgentId, not even an explicit nil
### GetScope

`func (o *AdminAgentLimitsCreateRequest) GetScope() string`

GetScope returns the Scope field if non-nil, zero value otherwise.

### GetScopeOk

`func (o *AdminAgentLimitsCreateRequest) GetScopeOk() (*string, bool)`

GetScopeOk returns a tuple with the Scope field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetScope

`func (o *AdminAgentLimitsCreateRequest) SetScope(v string)`

SetScope sets Scope field to given value.

### HasScope

`func (o *AdminAgentLimitsCreateRequest) HasScope() bool`

HasScope returns a boolean if a field has been set.

### GetWindow

`func (o *AdminAgentLimitsCreateRequest) GetWindow() string`

GetWindow returns the Window field if non-nil, zero value otherwise.

### GetWindowOk

`func (o *AdminAgentLimitsCreateRequest) GetWindowOk() (*string, bool)`

GetWindowOk returns a tuple with the Window field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWindow

`func (o *AdminAgentLimitsCreateRequest) SetWindow(v string)`

SetWindow sets Window field to given value.


### GetMaxCount

`func (o *AdminAgentLimitsCreateRequest) GetMaxCount() int32`

GetMaxCount returns the MaxCount field if non-nil, zero value otherwise.

### GetMaxCountOk

`func (o *AdminAgentLimitsCreateRequest) GetMaxCountOk() (*int32, bool)`

GetMaxCountOk returns a tuple with the MaxCount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxCount

`func (o *AdminAgentLimitsCreateRequest) SetMaxCount(v int32)`

SetMaxCount sets MaxCount field to given value.

### HasMaxCount

`func (o *AdminAgentLimitsCreateRequest) HasMaxCount() bool`

HasMaxCount returns a boolean if a field has been set.

### SetMaxCountNil

`func (o *AdminAgentLimitsCreateRequest) SetMaxCountNil(b bool)`

 SetMaxCountNil sets the value for MaxCount to be an explicit nil

### UnsetMaxCount
`func (o *AdminAgentLimitsCreateRequest) UnsetMaxCount()`

UnsetMaxCount ensures that no value is present for MaxCount, not even an explicit nil
### GetMaxAmount

`func (o *AdminAgentLimitsCreateRequest) GetMaxAmount() string`

GetMaxAmount returns the MaxAmount field if non-nil, zero value otherwise.

### GetMaxAmountOk

`func (o *AdminAgentLimitsCreateRequest) GetMaxAmountOk() (*string, bool)`

GetMaxAmountOk returns a tuple with the MaxAmount field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMaxAmount

`func (o *AdminAgentLimitsCreateRequest) SetMaxAmount(v string)`

SetMaxAmount sets MaxAmount field to given value.

### HasMaxAmount

`func (o *AdminAgentLimitsCreateRequest) HasMaxAmount() bool`

HasMaxAmount returns a boolean if a field has been set.

### SetMaxAmountNil

`func (o *AdminAgentLimitsCreateRequest) SetMaxAmountNil(b bool)`

 SetMaxAmountNil sets the value for MaxAmount to be an explicit nil

### UnsetMaxAmount
`func (o *AdminAgentLimitsCreateRequest) UnsetMaxAmount()`

UnsetMaxAmount ensures that no value is present for MaxAmount, not even an explicit nil
### GetCurrency

`func (o *AdminAgentLimitsCreateRequest) GetCurrency() string`

GetCurrency returns the Currency field if non-nil, zero value otherwise.

### GetCurrencyOk

`func (o *AdminAgentLimitsCreateRequest) GetCurrencyOk() (*string, bool)`

GetCurrencyOk returns a tuple with the Currency field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetCurrency

`func (o *AdminAgentLimitsCreateRequest) SetCurrency(v string)`

SetCurrency sets Currency field to given value.

### HasCurrency

`func (o *AdminAgentLimitsCreateRequest) HasCurrency() bool`

HasCurrency returns a boolean if a field has been set.

### SetCurrencyNil

`func (o *AdminAgentLimitsCreateRequest) SetCurrencyNil(b bool)`

 SetCurrencyNil sets the value for Currency to be an explicit nil

### UnsetCurrency
`func (o *AdminAgentLimitsCreateRequest) UnsetCurrency()`

UnsetCurrency ensures that no value is present for Currency, not even an explicit nil
### GetOnExceed

`func (o *AdminAgentLimitsCreateRequest) GetOnExceed() string`

GetOnExceed returns the OnExceed field if non-nil, zero value otherwise.

### GetOnExceedOk

`func (o *AdminAgentLimitsCreateRequest) GetOnExceedOk() (*string, bool)`

GetOnExceedOk returns a tuple with the OnExceed field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOnExceed

`func (o *AdminAgentLimitsCreateRequest) SetOnExceed(v string)`

SetOnExceed sets OnExceed field to given value.

### HasOnExceed

`func (o *AdminAgentLimitsCreateRequest) HasOnExceed() bool`

HasOnExceed returns a boolean if a field has been set.

### GetEnabled

`func (o *AdminAgentLimitsCreateRequest) GetEnabled() bool`

GetEnabled returns the Enabled field if non-nil, zero value otherwise.

### GetEnabledOk

`func (o *AdminAgentLimitsCreateRequest) GetEnabledOk() (*bool, bool)`

GetEnabledOk returns a tuple with the Enabled field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetEnabled

`func (o *AdminAgentLimitsCreateRequest) SetEnabled(v bool)`

SetEnabled sets Enabled field to given value.

### HasEnabled

`func (o *AdminAgentLimitsCreateRequest) HasEnabled() bool`

HasEnabled returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


