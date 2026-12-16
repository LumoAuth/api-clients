# CrossAppAccessPolicyWrite

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**ClientId** | Pointer to **string** | client_id of one of the organization&#39;s clients. | [optional] 
**TargetAudience** | Pointer to **string** | https issuer URL. One policy per client and target. | [optional] 
**TargetClientId** | Pointer to **NullableString** | Required for an active policy, except for a client that is identified by a client ID metadata document. | [optional] 
**AllowedScopes** | Pointer to **[]string** |  | [optional] 
**Active** | Pointer to **bool** |  | [optional] [default to true]

## Methods

### NewCrossAppAccessPolicyWrite

`func NewCrossAppAccessPolicyWrite() *CrossAppAccessPolicyWrite`

NewCrossAppAccessPolicyWrite instantiates a new CrossAppAccessPolicyWrite object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewCrossAppAccessPolicyWriteWithDefaults

`func NewCrossAppAccessPolicyWriteWithDefaults() *CrossAppAccessPolicyWrite`

NewCrossAppAccessPolicyWriteWithDefaults instantiates a new CrossAppAccessPolicyWrite object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetClientId

`func (o *CrossAppAccessPolicyWrite) GetClientId() string`

GetClientId returns the ClientId field if non-nil, zero value otherwise.

### GetClientIdOk

`func (o *CrossAppAccessPolicyWrite) GetClientIdOk() (*string, bool)`

GetClientIdOk returns a tuple with the ClientId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetClientId

`func (o *CrossAppAccessPolicyWrite) SetClientId(v string)`

SetClientId sets ClientId field to given value.

### HasClientId

`func (o *CrossAppAccessPolicyWrite) HasClientId() bool`

HasClientId returns a boolean if a field has been set.

### GetTargetAudience

`func (o *CrossAppAccessPolicyWrite) GetTargetAudience() string`

GetTargetAudience returns the TargetAudience field if non-nil, zero value otherwise.

### GetTargetAudienceOk

`func (o *CrossAppAccessPolicyWrite) GetTargetAudienceOk() (*string, bool)`

GetTargetAudienceOk returns a tuple with the TargetAudience field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTargetAudience

`func (o *CrossAppAccessPolicyWrite) SetTargetAudience(v string)`

SetTargetAudience sets TargetAudience field to given value.

### HasTargetAudience

`func (o *CrossAppAccessPolicyWrite) HasTargetAudience() bool`

HasTargetAudience returns a boolean if a field has been set.

### GetTargetClientId

`func (o *CrossAppAccessPolicyWrite) GetTargetClientId() string`

GetTargetClientId returns the TargetClientId field if non-nil, zero value otherwise.

### GetTargetClientIdOk

`func (o *CrossAppAccessPolicyWrite) GetTargetClientIdOk() (*string, bool)`

GetTargetClientIdOk returns a tuple with the TargetClientId field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTargetClientId

`func (o *CrossAppAccessPolicyWrite) SetTargetClientId(v string)`

SetTargetClientId sets TargetClientId field to given value.

### HasTargetClientId

`func (o *CrossAppAccessPolicyWrite) HasTargetClientId() bool`

HasTargetClientId returns a boolean if a field has been set.

### SetTargetClientIdNil

`func (o *CrossAppAccessPolicyWrite) SetTargetClientIdNil(b bool)`

 SetTargetClientIdNil sets the value for TargetClientId to be an explicit nil

### UnsetTargetClientId
`func (o *CrossAppAccessPolicyWrite) UnsetTargetClientId()`

UnsetTargetClientId ensures that no value is present for TargetClientId, not even an explicit nil
### GetAllowedScopes

`func (o *CrossAppAccessPolicyWrite) GetAllowedScopes() []string`

GetAllowedScopes returns the AllowedScopes field if non-nil, zero value otherwise.

### GetAllowedScopesOk

`func (o *CrossAppAccessPolicyWrite) GetAllowedScopesOk() (*[]string, bool)`

GetAllowedScopesOk returns a tuple with the AllowedScopes field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetAllowedScopes

`func (o *CrossAppAccessPolicyWrite) SetAllowedScopes(v []string)`

SetAllowedScopes sets AllowedScopes field to given value.

### HasAllowedScopes

`func (o *CrossAppAccessPolicyWrite) HasAllowedScopes() bool`

HasAllowedScopes returns a boolean if a field has been set.

### GetActive

`func (o *CrossAppAccessPolicyWrite) GetActive() bool`

GetActive returns the Active field if non-nil, zero value otherwise.

### GetActiveOk

`func (o *CrossAppAccessPolicyWrite) GetActiveOk() (*bool, bool)`

GetActiveOk returns a tuple with the Active field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetActive

`func (o *CrossAppAccessPolicyWrite) SetActive(v bool)`

SetActive sets Active field to given value.

### HasActive

`func (o *CrossAppAccessPolicyWrite) HasActive() bool`

HasActive returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


