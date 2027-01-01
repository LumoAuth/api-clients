# AttentionFinding

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**Id** | **int64** |  | 
**Type** | **string** | The kind of finding, for example &#x60;api_key.wide_access&#x60;. | 
**Source** | **string** |  | 
**Severity** | **string** |  | 
**Status** | **string** |  | 
**Title** | **string** |  | 
**Why** | Pointer to **string** | Why this kind of finding matters. | [optional] 
**Watch** | Pointer to **string** | What LumoAuth checks here. | [optional] 
**Facts** | [**[]AttentionFindingFactsInner**](AttentionFindingFactsInner.md) |  | 
**Subject** | Pointer to [**NullableAttentionFindingSubject**](AttentionFindingSubject.md) |  | [optional] 
**Occurrences** | Pointer to **int32** |  | [optional] 
**Drill** | Pointer to **bool** | True for a finding that a practice drill raised. | [optional] 
**FirstSeenAt** | Pointer to **time.Time** |  | [optional] 
**LastSeenAt** | Pointer to **time.Time** |  | [optional] 
**ClosedAt** | Pointer to **NullableTime** |  | [optional] 
**ClosedBy** | Pointer to **NullableString** |  | [optional] 
**Resolution** | Pointer to **NullableString** | How the finding was closed, in words. | [optional] 
**MayAnswer** | Pointer to **bool** | True when this caller may answer the open finding. | [optional] 
**Fix** | Pointer to [**NullableNextStepCardSecondaryAction**](NextStepCardSecondaryAction.md) |  | [optional] 
**Remedies** | [**[]AttentionFindingRemediesInner**](AttentionFindingRemediesInner.md) |  | 
**PortalUrl** | Pointer to **string** |  | [optional] 

## Methods

### NewAttentionFinding

`func NewAttentionFinding(id int64, type_ string, source string, severity string, status string, title string, facts []AttentionFindingFactsInner, remedies []AttentionFindingRemediesInner, ) *AttentionFinding`

NewAttentionFinding instantiates a new AttentionFinding object
This constructor will assign default values to properties that have it defined,
and makes sure properties required by API are set, but the set of arguments
will change when the set of required properties is changed

### NewAttentionFindingWithDefaults

`func NewAttentionFindingWithDefaults() *AttentionFinding`

NewAttentionFindingWithDefaults instantiates a new AttentionFinding object
This constructor will only assign default values to properties that have it defined,
but it doesn't guarantee that properties required by API are set

### GetId

`func (o *AttentionFinding) GetId() int64`

GetId returns the Id field if non-nil, zero value otherwise.

### GetIdOk

`func (o *AttentionFinding) GetIdOk() (*int64, bool)`

GetIdOk returns a tuple with the Id field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetId

`func (o *AttentionFinding) SetId(v int64)`

SetId sets Id field to given value.


### GetType

`func (o *AttentionFinding) GetType() string`

GetType returns the Type field if non-nil, zero value otherwise.

### GetTypeOk

`func (o *AttentionFinding) GetTypeOk() (*string, bool)`

GetTypeOk returns a tuple with the Type field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetType

`func (o *AttentionFinding) SetType(v string)`

SetType sets Type field to given value.


### GetSource

`func (o *AttentionFinding) GetSource() string`

GetSource returns the Source field if non-nil, zero value otherwise.

### GetSourceOk

`func (o *AttentionFinding) GetSourceOk() (*string, bool)`

GetSourceOk returns a tuple with the Source field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSource

`func (o *AttentionFinding) SetSource(v string)`

SetSource sets Source field to given value.


### GetSeverity

`func (o *AttentionFinding) GetSeverity() string`

GetSeverity returns the Severity field if non-nil, zero value otherwise.

### GetSeverityOk

`func (o *AttentionFinding) GetSeverityOk() (*string, bool)`

GetSeverityOk returns a tuple with the Severity field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSeverity

`func (o *AttentionFinding) SetSeverity(v string)`

SetSeverity sets Severity field to given value.


### GetStatus

`func (o *AttentionFinding) GetStatus() string`

GetStatus returns the Status field if non-nil, zero value otherwise.

### GetStatusOk

`func (o *AttentionFinding) GetStatusOk() (*string, bool)`

GetStatusOk returns a tuple with the Status field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetStatus

`func (o *AttentionFinding) SetStatus(v string)`

SetStatus sets Status field to given value.


### GetTitle

`func (o *AttentionFinding) GetTitle() string`

GetTitle returns the Title field if non-nil, zero value otherwise.

### GetTitleOk

`func (o *AttentionFinding) GetTitleOk() (*string, bool)`

GetTitleOk returns a tuple with the Title field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetTitle

`func (o *AttentionFinding) SetTitle(v string)`

SetTitle sets Title field to given value.


### GetWhy

`func (o *AttentionFinding) GetWhy() string`

GetWhy returns the Why field if non-nil, zero value otherwise.

### GetWhyOk

`func (o *AttentionFinding) GetWhyOk() (*string, bool)`

GetWhyOk returns a tuple with the Why field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWhy

`func (o *AttentionFinding) SetWhy(v string)`

SetWhy sets Why field to given value.

### HasWhy

`func (o *AttentionFinding) HasWhy() bool`

HasWhy returns a boolean if a field has been set.

### GetWatch

`func (o *AttentionFinding) GetWatch() string`

GetWatch returns the Watch field if non-nil, zero value otherwise.

### GetWatchOk

`func (o *AttentionFinding) GetWatchOk() (*string, bool)`

GetWatchOk returns a tuple with the Watch field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetWatch

`func (o *AttentionFinding) SetWatch(v string)`

SetWatch sets Watch field to given value.

### HasWatch

`func (o *AttentionFinding) HasWatch() bool`

HasWatch returns a boolean if a field has been set.

### GetFacts

`func (o *AttentionFinding) GetFacts() []AttentionFindingFactsInner`

GetFacts returns the Facts field if non-nil, zero value otherwise.

### GetFactsOk

`func (o *AttentionFinding) GetFactsOk() (*[]AttentionFindingFactsInner, bool)`

GetFactsOk returns a tuple with the Facts field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFacts

`func (o *AttentionFinding) SetFacts(v []AttentionFindingFactsInner)`

SetFacts sets Facts field to given value.


### GetSubject

`func (o *AttentionFinding) GetSubject() AttentionFindingSubject`

GetSubject returns the Subject field if non-nil, zero value otherwise.

### GetSubjectOk

`func (o *AttentionFinding) GetSubjectOk() (*AttentionFindingSubject, bool)`

GetSubjectOk returns a tuple with the Subject field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetSubject

`func (o *AttentionFinding) SetSubject(v AttentionFindingSubject)`

SetSubject sets Subject field to given value.

### HasSubject

`func (o *AttentionFinding) HasSubject() bool`

HasSubject returns a boolean if a field has been set.

### SetSubjectNil

`func (o *AttentionFinding) SetSubjectNil(b bool)`

 SetSubjectNil sets the value for Subject to be an explicit nil

### UnsetSubject
`func (o *AttentionFinding) UnsetSubject()`

UnsetSubject ensures that no value is present for Subject, not even an explicit nil
### GetOccurrences

`func (o *AttentionFinding) GetOccurrences() int32`

GetOccurrences returns the Occurrences field if non-nil, zero value otherwise.

### GetOccurrencesOk

`func (o *AttentionFinding) GetOccurrencesOk() (*int32, bool)`

GetOccurrencesOk returns a tuple with the Occurrences field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetOccurrences

`func (o *AttentionFinding) SetOccurrences(v int32)`

SetOccurrences sets Occurrences field to given value.

### HasOccurrences

`func (o *AttentionFinding) HasOccurrences() bool`

HasOccurrences returns a boolean if a field has been set.

### GetDrill

`func (o *AttentionFinding) GetDrill() bool`

GetDrill returns the Drill field if non-nil, zero value otherwise.

### GetDrillOk

`func (o *AttentionFinding) GetDrillOk() (*bool, bool)`

GetDrillOk returns a tuple with the Drill field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetDrill

`func (o *AttentionFinding) SetDrill(v bool)`

SetDrill sets Drill field to given value.

### HasDrill

`func (o *AttentionFinding) HasDrill() bool`

HasDrill returns a boolean if a field has been set.

### GetFirstSeenAt

`func (o *AttentionFinding) GetFirstSeenAt() time.Time`

GetFirstSeenAt returns the FirstSeenAt field if non-nil, zero value otherwise.

### GetFirstSeenAtOk

`func (o *AttentionFinding) GetFirstSeenAtOk() (*time.Time, bool)`

GetFirstSeenAtOk returns a tuple with the FirstSeenAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFirstSeenAt

`func (o *AttentionFinding) SetFirstSeenAt(v time.Time)`

SetFirstSeenAt sets FirstSeenAt field to given value.

### HasFirstSeenAt

`func (o *AttentionFinding) HasFirstSeenAt() bool`

HasFirstSeenAt returns a boolean if a field has been set.

### GetLastSeenAt

`func (o *AttentionFinding) GetLastSeenAt() time.Time`

GetLastSeenAt returns the LastSeenAt field if non-nil, zero value otherwise.

### GetLastSeenAtOk

`func (o *AttentionFinding) GetLastSeenAtOk() (*time.Time, bool)`

GetLastSeenAtOk returns a tuple with the LastSeenAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetLastSeenAt

`func (o *AttentionFinding) SetLastSeenAt(v time.Time)`

SetLastSeenAt sets LastSeenAt field to given value.

### HasLastSeenAt

`func (o *AttentionFinding) HasLastSeenAt() bool`

HasLastSeenAt returns a boolean if a field has been set.

### GetClosedAt

`func (o *AttentionFinding) GetClosedAt() time.Time`

GetClosedAt returns the ClosedAt field if non-nil, zero value otherwise.

### GetClosedAtOk

`func (o *AttentionFinding) GetClosedAtOk() (*time.Time, bool)`

GetClosedAtOk returns a tuple with the ClosedAt field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetClosedAt

`func (o *AttentionFinding) SetClosedAt(v time.Time)`

SetClosedAt sets ClosedAt field to given value.

### HasClosedAt

`func (o *AttentionFinding) HasClosedAt() bool`

HasClosedAt returns a boolean if a field has been set.

### SetClosedAtNil

`func (o *AttentionFinding) SetClosedAtNil(b bool)`

 SetClosedAtNil sets the value for ClosedAt to be an explicit nil

### UnsetClosedAt
`func (o *AttentionFinding) UnsetClosedAt()`

UnsetClosedAt ensures that no value is present for ClosedAt, not even an explicit nil
### GetClosedBy

`func (o *AttentionFinding) GetClosedBy() string`

GetClosedBy returns the ClosedBy field if non-nil, zero value otherwise.

### GetClosedByOk

`func (o *AttentionFinding) GetClosedByOk() (*string, bool)`

GetClosedByOk returns a tuple with the ClosedBy field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetClosedBy

`func (o *AttentionFinding) SetClosedBy(v string)`

SetClosedBy sets ClosedBy field to given value.

### HasClosedBy

`func (o *AttentionFinding) HasClosedBy() bool`

HasClosedBy returns a boolean if a field has been set.

### SetClosedByNil

`func (o *AttentionFinding) SetClosedByNil(b bool)`

 SetClosedByNil sets the value for ClosedBy to be an explicit nil

### UnsetClosedBy
`func (o *AttentionFinding) UnsetClosedBy()`

UnsetClosedBy ensures that no value is present for ClosedBy, not even an explicit nil
### GetResolution

`func (o *AttentionFinding) GetResolution() string`

GetResolution returns the Resolution field if non-nil, zero value otherwise.

### GetResolutionOk

`func (o *AttentionFinding) GetResolutionOk() (*string, bool)`

GetResolutionOk returns a tuple with the Resolution field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetResolution

`func (o *AttentionFinding) SetResolution(v string)`

SetResolution sets Resolution field to given value.

### HasResolution

`func (o *AttentionFinding) HasResolution() bool`

HasResolution returns a boolean if a field has been set.

### SetResolutionNil

`func (o *AttentionFinding) SetResolutionNil(b bool)`

 SetResolutionNil sets the value for Resolution to be an explicit nil

### UnsetResolution
`func (o *AttentionFinding) UnsetResolution()`

UnsetResolution ensures that no value is present for Resolution, not even an explicit nil
### GetMayAnswer

`func (o *AttentionFinding) GetMayAnswer() bool`

GetMayAnswer returns the MayAnswer field if non-nil, zero value otherwise.

### GetMayAnswerOk

`func (o *AttentionFinding) GetMayAnswerOk() (*bool, bool)`

GetMayAnswerOk returns a tuple with the MayAnswer field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetMayAnswer

`func (o *AttentionFinding) SetMayAnswer(v bool)`

SetMayAnswer sets MayAnswer field to given value.

### HasMayAnswer

`func (o *AttentionFinding) HasMayAnswer() bool`

HasMayAnswer returns a boolean if a field has been set.

### GetFix

`func (o *AttentionFinding) GetFix() NextStepCardSecondaryAction`

GetFix returns the Fix field if non-nil, zero value otherwise.

### GetFixOk

`func (o *AttentionFinding) GetFixOk() (*NextStepCardSecondaryAction, bool)`

GetFixOk returns a tuple with the Fix field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetFix

`func (o *AttentionFinding) SetFix(v NextStepCardSecondaryAction)`

SetFix sets Fix field to given value.

### HasFix

`func (o *AttentionFinding) HasFix() bool`

HasFix returns a boolean if a field has been set.

### SetFixNil

`func (o *AttentionFinding) SetFixNil(b bool)`

 SetFixNil sets the value for Fix to be an explicit nil

### UnsetFix
`func (o *AttentionFinding) UnsetFix()`

UnsetFix ensures that no value is present for Fix, not even an explicit nil
### GetRemedies

`func (o *AttentionFinding) GetRemedies() []AttentionFindingRemediesInner`

GetRemedies returns the Remedies field if non-nil, zero value otherwise.

### GetRemediesOk

`func (o *AttentionFinding) GetRemediesOk() (*[]AttentionFindingRemediesInner, bool)`

GetRemediesOk returns a tuple with the Remedies field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetRemedies

`func (o *AttentionFinding) SetRemedies(v []AttentionFindingRemediesInner)`

SetRemedies sets Remedies field to given value.


### GetPortalUrl

`func (o *AttentionFinding) GetPortalUrl() string`

GetPortalUrl returns the PortalUrl field if non-nil, zero value otherwise.

### GetPortalUrlOk

`func (o *AttentionFinding) GetPortalUrlOk() (*string, bool)`

GetPortalUrlOk returns a tuple with the PortalUrl field if it's non-nil, zero value otherwise
and a boolean to check if the value has been set.

### SetPortalUrl

`func (o *AttentionFinding) SetPortalUrl(v string)`

SetPortalUrl sets PortalUrl field to given value.

### HasPortalUrl

`func (o *AttentionFinding) HasPortalUrl() bool`

HasPortalUrl returns a boolean if a field has been set.


[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


